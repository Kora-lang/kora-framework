//! Production Background Job Queue, Priority Lanes, Delayed Scheduling,
//! Exponential Backoff, Deduplication, Dead-Letter Replay, and Cron Expression Engine.

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::sync::Mutex;

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, Default)]
pub enum JobPriority {
    Low = 0,
    #[default]
    Normal = 1,
    High = 2,
    Critical = 3,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Job {
    pub id: String,
    pub name: String,
    pub payload: String,
    pub priority: JobPriority,
    pub attempts: usize,
    pub max_attempts: usize,
    pub run_at_ms: u64,
    pub dedup_key: Option<String>,
}

#[derive(Default)]
struct QueueState {
    pending: VecDeque<Job>,
    in_flight: HashMap<String, (Job, u64)>,
    dead_letter: Vec<Job>,
    dedup_keys: HashSet<String>,
    cancelled: HashSet<String>,
}

#[derive(Clone, Default)]
pub struct QueueEngine {
    state: Arc<Mutex<QueueState>>,
    seq: Arc<AtomicU64>,
}

impl QueueEngine {
    pub fn new() -> Self {
        Self::default()
    }

    pub async fn push(&self, name: &str, payload: &str, max_attempts: usize) -> String {
        self.push_with_options(name, payload, max_attempts, JobPriority::Normal, 0, None)
            .await
            .unwrap_or_default()
    }

    pub async fn push_with_options(
        &self,
        name: &str,
        payload: &str,
        max_attempts: usize,
        priority: JobPriority,
        delay_ms: u64,
        dedup_key: Option<String>,
    ) -> Result<String, String> {
        let mut st = self.state.lock().await;
        if let Some(ref dk) = dedup_key
            && !st.dedup_keys.insert(dk.clone())
        {
            return Err(format!("duplicate job suppressed for key `{dk}`"));
        }
        let n = self.seq.fetch_add(1, Ordering::Relaxed) + 1;
        let id = format!("job_{}_{}", now_ms(), n);
        let job = Job {
            id: id.clone(),
            name: name.to_string(),
            payload: payload.to_string(),
            priority,
            attempts: 0,
            max_attempts: max_attempts.max(1),
            run_at_ms: now_ms().saturating_add(delay_ms),
            dedup_key,
        };
        st.pending.push_back(job);
        Ok(id)
    }

    /// Pops the highest-priority ready job (`run_at_ms <= now`).
    pub async fn pop(&self) -> Option<Job> {
        self.pop_with_visibility(30_000).await
    }

    pub async fn pop_with_visibility(&self, visibility_timeout_ms: u64) -> Option<Job> {
        let now = now_ms();
        let mut st = self.state.lock().await;

        // Reclaim expired in-flight jobs from crashed workers
        let expired_ids: Vec<String> = st
            .in_flight
            .iter()
            .filter(|(_, (_, deadline))| *deadline <= now)
            .map(|(id, _)| id.clone())
            .collect();
        for id in expired_ids {
            if let Some((job, _)) = st.in_flight.remove(&id) {
                st.pending.push_back(job);
            }
        }

        // Select highest priority ready job
        let best_idx = st
            .pending
            .iter()
            .enumerate()
            .filter(|(_, j)| j.run_at_ms <= now && !st.cancelled.contains(&j.id))
            .max_by_key(|(_, j)| j.priority)
            .map(|(idx, _)| idx)?;

        let job = st.pending.remove(best_idx)?;
        st.in_flight
            .insert(job.id.clone(), (job.clone(), now + visibility_timeout_ms));
        Some(job)
    }

    pub async fn ack(&self, job_id: &str) -> bool {
        let mut st = self.state.lock().await;
        if let Some((job, _)) = st.in_flight.remove(job_id) {
            if let Some(dk) = job.dedup_key {
                st.dedup_keys.remove(&dk);
            }
            return true;
        }
        false
    }

    pub async fn cancel(&self, job_id: &str) {
        let mut st = self.state.lock().await;
        st.cancelled.insert(job_id.to_string());
        st.pending.retain(|j| j.id != job_id);
    }

    pub async fn fail_job(&self, job: Job) {
        self.fail_job_with_backoff(job, 0).await;
    }

    /// Retries with exponential backoff (`base_delay_ms * 2^(attempts-1)`) or moves to DLQ.
    pub async fn fail_job_with_backoff(&self, mut job: Job, base_delay_ms: u64) {
        let mut st = self.state.lock().await;
        st.in_flight.remove(&job.id);
        job.attempts += 1;
        if job.attempts >= job.max_attempts {
            if let Some(ref dk) = job.dedup_key {
                st.dedup_keys.remove(dk);
            }
            st.dead_letter.push(job);
        } else {
            let backoff = base_delay_ms.saturating_mul(1u64 << (job.attempts.min(10) - 1));
            job.run_at_ms = now_ms().saturating_add(backoff);
            st.pending.push_back(job);
        }
    }

    pub async fn dead_letter_count(&self) -> usize {
        self.state.lock().await.dead_letter.len()
    }

    /// Re-enqueues all dead-letter jobs with reset attempt counters.
    pub async fn replay_dead_letter(&self) -> usize {
        let mut st = self.state.lock().await;
        let jobs: Vec<Job> = std::mem::take(&mut st.dead_letter);
        let count = jobs.len();
        for mut j in jobs {
            j.attempts = 0;
            j.run_at_ms = now_ms();
            st.pending.push_back(j);
        }
        count
    }
}

/// 5-field standard Cron expression parser (`minute hour dom month dow`).
#[derive(Debug, Clone)]
pub struct CronSchedule {
    minutes: Vec<u8>,
    hours: Vec<u8>,
    days_of_month: Vec<u8>,
    months: Vec<u8>,
    days_of_week: Vec<u8>,
}

impl CronSchedule {
    pub fn parse(expr: &str) -> Result<Self, String> {
        let fields: Vec<&str> = expr.split_whitespace().collect();
        if fields.len() != 5 {
            return Err("cron expression must have exactly 5 fields".to_string());
        }
        Ok(Self {
            minutes: parse_cron_field(fields[0], 0, 59)?,
            hours: parse_cron_field(fields[1], 0, 23)?,
            days_of_month: parse_cron_field(fields[2], 1, 31)?,
            months: parse_cron_field(fields[3], 1, 12)?,
            days_of_week: parse_cron_field(fields[4], 0, 6)?,
        })
    }

    pub fn matches(&self, minute: u8, hour: u8, dom: u8, month: u8, dow: u8) -> bool {
        self.minutes.contains(&minute)
            && self.hours.contains(&hour)
            && self.days_of_month.contains(&dom)
            && self.months.contains(&month)
            && self.days_of_week.contains(&dow)
    }
}

fn parse_cron_field(field: &str, min: u8, max: u8) -> Result<Vec<u8>, String> {
    let mut vals = Vec::new();
    for part in field.split(',') {
        if part == "*" {
            vals.extend(min..=max);
        } else if let Some(step_str) = part.strip_prefix("*/") {
            let step: u8 = step_str
                .parse()
                .map_err(|_| format!("invalid cron step `{part}`"))?;
            if step == 0 {
                return Err("cron step cannot be 0".to_string());
            }
            let mut cur = min;
            while cur <= max {
                vals.push(cur);
                match cur.checked_add(step) {
                    Some(next) => cur = next,
                    None => break,
                }
            }
        } else if let Some((start_s, end_s)) = part.split_once('-') {
            let s: u8 = start_s
                .parse()
                .map_err(|_| format!("invalid range `{part}`"))?;
            let e: u8 = end_s
                .parse()
                .map_err(|_| format!("invalid range `{part}`"))?;
            if s < min || e > max || s > e {
                return Err(format!("cron range out of bounds `{part}`"));
            }
            vals.extend(s..=e);
        } else {
            let v: u8 = part
                .parse()
                .map_err(|_| format!("invalid cron value `{part}`"))?;
            if v < min || v > max {
                return Err(format!("cron value out of bounds `{part}`"));
            }
            vals.push(v);
        }
    }
    vals.sort_unstable();
    vals.dedup();
    Ok(vals)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn priority_dedup_dlq_replay_and_cron_work() {
        let q = QueueEngine::new();
        q.push_with_options("low_task", "{}", 2, JobPriority::Low, 0, None)
            .await
            .unwrap();
        q.push_with_options(
            "crit_task",
            "{}",
            2,
            JobPriority::Critical,
            0,
            Some("k1".into()),
        )
        .await
        .unwrap();
        assert!(
            q.push_with_options("dup", "{}", 2, JobPriority::Normal, 0, Some("k1".into()))
                .await
                .is_err()
        );

        let first = q.pop().await.unwrap();
        assert_eq!(first.name, "crit_task");
        q.fail_job(first).await;
        let retry = q.pop().await.unwrap();
        assert_eq!(retry.name, "crit_task");
        q.fail_job(retry).await;
        assert_eq!(q.dead_letter_count().await, 1);

        assert_eq!(q.replay_dead_letter().await, 1);
        assert_eq!(q.dead_letter_count().await, 0);

        let cron = CronSchedule::parse("*/15 9-17 * * 1-5").unwrap();
        assert!(cron.matches(30, 10, 15, 12, 2));
        assert!(!cron.matches(7, 10, 15, 12, 2));
        assert!(!cron.matches(30, 10, 15, 12, 0));
    }
}
