//! Security (Channel ACL Denial, Stale Presence Eviction, Bounded SSE Replay) & Perf Tests for `kora-realtime`.

use kora_realtime::{ChannelAuthorizer, RealtimeHub, SseReplayBuffer};
use std::time::Instant;

struct TenantAcl;
impl ChannelAuthorizer for TenantAcl {
    fn can_subscribe(&self, principal: &str, topic: &str) -> bool {
        topic.starts_with(&format!("tenant:{principal}:"))
    }
    fn can_publish(&self, principal: &str, topic: &str) -> bool {
        topic.starts_with(&format!("tenant:{principal}:"))
    }
}

#[tokio::test]
async fn security_enforces_topic_acl_bounded_sse_buffer_and_stale_eviction() {
    let hub = RealtimeHub::new();
    // Cross-tenant subscription must be denied
    assert!(
        hub.subscribe_authorized("alice", "tenant:bob:orders", &TenantAcl)
            .await
            .is_err()
    );
    let mut rx = hub
        .subscribe_authorized("alice", "tenant:alice:orders", &TenantAcl)
        .await
        .unwrap();
    hub.publish("tenant:alice:orders", "created").await.unwrap();
    assert_eq!(rx.recv().await.unwrap(), "created");

    // Stale members evicted when TTL=0
    hub.join_room("room:1", "ghost_user", "{}").await;
    tokio::time::sleep(std::time::Duration::from_millis(5)).await;
    let evicted = hub.evict_stale_members("room:1", 1).await;
    assert_eq!(evicted, 1);
    assert!(hub.room_members("room:1").await.is_empty());

    // Bounded SSE replay buffer caps memory
    let mut buf = SseReplayBuffer::new(3);
    for i in 1..=10 {
        buf.push(Some("tick".into()), format!("msg-{i}"));
    }
    let replayed = buf.replay_since(0);
    assert_eq!(replayed.len(), 3);
}

#[tokio::test]
async fn perf_broadcasts_5000_realtime_messages_quickly() {
    let hub = RealtimeHub::new();
    let _rx = hub.subscribe("telemetry").await;
    let t0 = Instant::now();
    for i in 0..5_000 {
        let _ = hub.publish("telemetry", &format!("frame-{i}")).await;
    }
    assert!(
        t0.elapsed().as_millis() < 2000,
        "RealtimeHub broadcast regression: {:?}",
        t0.elapsed()
    );
}
