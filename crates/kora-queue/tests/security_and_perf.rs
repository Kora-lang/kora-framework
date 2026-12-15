//! Security/Reliability (Dedup, Cancellation, Malformed Cron Rejection, DLQ Replay) & Perf Tests for `kora-queue`.

use kora_queue::{CronSchedule, JobPriority, QueueEngine};
use std::time::Instant;

#[tokio::test]
async fn reliability_enforces_dedup_cancellation_dlq_replay_and_rejects_bad_cron() {
    // Reject malformed cron specs
    assert!(CronSchedule::parse("* * *").is_err());
    assert!(CronSchedule::parse("*/0 * * * *").is_err());
    let cron = CronSchedule::parse("*/15 9 * * 1").unwrap();
    assert!(cron.matches(30, 9, 1, 1, 1));
    assert!(!cron.matches(31, 9, 1, 1, 1));

    let q = QueueEngine::new();
    let j1 = q
        .push_with_options(
            "charge",
            "{}",
            1,
            JobPriority::High,
            0,
            Some("idem-1".into()),
        )
        .await
        .unwrap();
    let dup = q
        .push_with_options(
            "charge",
            "{}",
            1,
            JobPriority::High,
            0,
            Some("idem-1".into()),
        )
        .await;
    assert!(dup.is_err(), "dedup_key must reject duplicate job creation");

    let j_cancel = q.push("notify", "{}", 1).await;
    q.cancel(&j_cancel).await;

    let popped = q.pop_with_visibility(5_000).await.unwrap();
    assert_eq!(popped.id, j1);
    q.fail_job(popped).await;
    assert_eq!(q.dead_letter_count().await, 1);
    assert_eq!(q.replay_dead_letter().await, 1);
    assert_eq!(q.dead_letter_count().await, 0);
}

#[tokio::test]
async fn perf_enqueues_and_dequeues_3000_priority_jobs_quickly() {
    let q = QueueEngine::new();
    let t0 = Instant::now();
    for i in 0..3_000 {
        let prio = if i % 10 == 0 {
            JobPriority::Critical
        } else {
            JobPriority::Normal
        };
        let _ = q.push_with_options("work", "{}", 1, prio, 0, None).await;
    }
    let mut processed = 0usize;
    while let Some(job) = q.pop().await {
        assert!(q.ack(&job.id).await);
        processed += 1;
    }
    assert_eq!(processed, 3_000);
    assert!(
        t0.elapsed().as_millis() < 2500,
        "JobQueue throughput regression: {:?}",
        t0.elapsed()
    );
}
