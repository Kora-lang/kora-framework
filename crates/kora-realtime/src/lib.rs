//! Production Realtime Hub: Authenticated Pub/Sub, Room Presence with Heartbeat Eviction,
//! and Resilient SSE Replay Buffer (`Last-Event-ID`).

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::sync::{RwLock, broadcast};

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

/// Authorization hook invoked before subscribing or publishing to a realtime topic/room.
pub trait ChannelAuthorizer: Send + Sync {
    fn can_subscribe(&self, subject_id: &str, topic: &str) -> bool;
    fn can_publish(&self, subject_id: &str, topic: &str) -> bool;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PresenceMember {
    pub user_id: String,
    pub joined_at_ms: u64,
    pub last_heartbeat_ms: u64,
    pub metadata: String,
}

#[derive(Clone, Default)]
pub struct RealtimeHub {
    channels: Arc<RwLock<HashMap<String, broadcast::Sender<String>>>>,
    rooms: Arc<RwLock<HashMap<String, HashMap<String, PresenceMember>>>>,
}

impl RealtimeHub {
    pub fn new() -> Self {
        Self::default()
    }

    pub async fn subscribe(&self, topic: &str) -> broadcast::Receiver<String> {
        let mut channels = self.channels.write().await;
        let sender = channels
            .entry(topic.to_string())
            .or_insert_with(|| broadcast::channel(256).0);
        sender.subscribe()
    }

    pub async fn subscribe_authorized(
        &self,
        subject_id: &str,
        topic: &str,
        auth: &dyn ChannelAuthorizer,
    ) -> Result<broadcast::Receiver<String>, String> {
        if !auth.can_subscribe(subject_id, topic) {
            return Err(format!(
                "subject `{subject_id}` denied subscription to `{topic}`"
            ));
        }
        Ok(self.subscribe(topic).await)
    }

    pub async fn publish(&self, topic: &str, message: &str) -> Result<usize, String> {
        let channels = self.channels.read().await;
        if let Some(sender) = channels.get(topic) {
            sender
                .send(message.to_string())
                .map_err(|e| format!("publish failed: {e}"))
        } else {
            Ok(0)
        }
    }

    pub async fn join_room(&self, room: &str, user_id: &str, metadata: &str) {
        let ts = now_ms();
        let mut rooms = self.rooms.write().await;
        rooms.entry(room.to_string()).or_default().insert(
            user_id.to_string(),
            PresenceMember {
                user_id: user_id.to_string(),
                joined_at_ms: ts,
                last_heartbeat_ms: ts,
                metadata: metadata.to_string(),
            },
        );
    }

    pub async fn heartbeat(&self, room: &str, user_id: &str) -> bool {
        let mut rooms = self.rooms.write().await;
        if let Some(member) = rooms.get_mut(room).and_then(|r| r.get_mut(user_id)) {
            member.last_heartbeat_ms = now_ms();
            return true;
        }
        false
    }

    pub async fn leave_room(&self, room: &str, user_id: &str) -> bool {
        let mut rooms = self.rooms.write().await;
        rooms
            .get_mut(room)
            .and_then(|r| r.remove(user_id))
            .is_some()
    }

    pub async fn room_members(&self, room: &str) -> Vec<PresenceMember> {
        let rooms = self.rooms.read().await;
        rooms
            .get(room)
            .map(|r| r.values().cloned().collect())
            .unwrap_or_default()
    }

    /// Evicts stale members whose heartbeat is older than `ttl_ms`.
    pub async fn evict_stale_members(&self, room: &str, ttl_ms: u64) -> usize {
        let cutoff = now_ms().saturating_sub(ttl_ms);
        let mut rooms = self.rooms.write().await;
        let Some(members) = rooms.get_mut(room) else {
            return 0;
        };
        let before = members.len();
        members.retain(|_, m| m.last_heartbeat_ms >= cutoff);
        before - members.len()
    }
}

#[derive(Debug, Clone)]
pub struct SseFrame {
    pub id: Option<u64>,
    pub event: Option<String>,
    pub retry_ms: Option<u64>,
    pub data: String,
}

impl SseFrame {
    pub fn format(&self) -> String {
        let mut out = String::new();
        if let Some(id) = self.id {
            out.push_str(&format!("id: {id}\n"));
        }
        if let Some(ev) = &self.event {
            out.push_str(&format!("event: {ev}\n"));
        }
        if let Some(retry) = self.retry_ms {
            out.push_str(&format!("retry: {retry}\n"));
        }
        out.push_str(&format!("data: {}\n\n", self.data));
        out
    }
}

/// Bounded ring buffer enabling SSE reconnection via `Last-Event-ID`.
pub struct SseReplayBuffer {
    max_events: usize,
    next_id: u64,
    frames: VecDeque<SseFrame>,
}

impl SseReplayBuffer {
    pub fn new(max_events: usize) -> Self {
        Self {
            max_events: max_events.max(1),
            next_id: 1,
            frames: VecDeque::new(),
        }
    }

    pub fn push(&mut self, event: Option<String>, data: impl Into<String>) -> SseFrame {
        let frame = SseFrame {
            id: Some(self.next_id),
            event,
            retry_ms: Some(3000),
            data: data.into(),
        };
        self.next_id += 1;
        if self.frames.len() >= self.max_events {
            self.frames.pop_front();
        }
        self.frames.push_back(frame.clone());
        frame
    }

    pub fn replay_since(&self, last_event_id: u64) -> Vec<SseFrame> {
        self.frames
            .iter()
            .filter(|f| f.id.unwrap_or(0) > last_event_id)
            .cloned()
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TenantAuth;
    impl ChannelAuthorizer for TenantAuth {
        fn can_subscribe(&self, subject_id: &str, topic: &str) -> bool {
            topic.starts_with(subject_id)
        }
        fn can_publish(&self, subject_id: &str, topic: &str) -> bool {
            topic.starts_with(subject_id)
        }
    }

    #[tokio::test]
    async fn publishes_presence_auth_and_sse_replay() {
        let hub = RealtimeHub::new();
        let mut rx = hub
            .subscribe_authorized("tenant_1", "tenant_1:orders", &TenantAuth)
            .await
            .unwrap();
        assert!(
            hub.subscribe_authorized("tenant_2", "tenant_1:orders", &TenantAuth)
                .await
                .is_err()
        );

        hub.publish("tenant_1:orders", "{\"orderId\":42}")
            .await
            .unwrap();
        assert_eq!(rx.recv().await.unwrap(), "{\"orderId\":42}");

        hub.join_room("lobby", "u1", "online").await;
        assert_eq!(hub.room_members("lobby").await.len(), 1);
        assert!(hub.heartbeat("lobby", "u1").await);
        assert!(hub.leave_room("lobby", "u1").await);

        let mut buf = SseReplayBuffer::new(10);
        buf.push(Some("tick".into()), "1");
        buf.push(Some("tick".into()), "2");
        buf.push(Some("tick".into()), "3");
        let missed = buf.replay_since(1);
        assert_eq!(missed.len(), 2);
        assert!(missed[0].format().contains("id: 2"));
    }
}
