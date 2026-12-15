//! Security/Integrity (Idempotent Replay Defense, Reverse SAGA Compensation) & Perf Tests for `kora-events`.

use kora_events::{
    CommandBus, DomainEventEnvelope, EventBus, OutboxStore, QueryBus, SagaOrchestrator,
};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, RwLock};
use std::time::Instant;

#[test]
fn integrity_enforces_event_idempotency_and_exact_reverse_saga_compensation() {
    let bus = EventBus::new();
    let count = Arc::new(AtomicUsize::new(0));
    let c = count.clone();
    bus.subscribe("wallet.debited", move |_| {
        c.fetch_add(1, Ordering::SeqCst);
        Ok(())
    });

    let ev = DomainEventEnvelope::new("wallet.debited", "wal_1", serde_json::json!({"cents": 500}));
    let outbox = OutboxStore::new();
    outbox.append(ev.clone());
    assert_eq!(outbox.relay_all(&bus).unwrap(), 1);
    // Replaying the exact same event_id must NOT double-debit!
    assert_eq!(bus.publish(&ev).unwrap(), 0);
    assert_eq!(count.load(Ordering::SeqCst), 1);

    let trace = Arc::new(RwLock::new(Vec::<String>::new()));
    let t1 = trace.clone();
    let t2 = trace.clone();
    let saga = SagaOrchestrator::new()
        .add_step(
            "step1",
            || Ok(()),
            move || {
                t1.write().unwrap().push("undo1".into());
                Ok(())
            },
        )
        .add_step(
            "step2",
            || Ok(()),
            move || {
                t2.write().unwrap().push("undo2".into());
                Ok(())
            },
        )
        .add_step("step3", || Err("downstream 503".into()), || Ok(()));
    let rep = saga.run();
    assert!(!rep.succeeded);
    assert_eq!(*trace.read().unwrap(), vec!["undo2", "undo1"]);
}

#[test]
fn perf_dispatches_10k_cqrs_commands_and_queries_fast() {
    struct Inc(i64);
    struct Double(i64);

    let cmds = CommandBus::new();
    cmds.register(|c: Inc| Ok(c.0 + 1));
    let queries = QueryBus::new();
    queries.register(|q: Double| Ok(q.0 * 2));

    let t0 = Instant::now();
    for i in 0..10_000i64 {
        assert_eq!(cmds.dispatch::<Inc, i64>(Inc(i)).unwrap(), i + 1);
        assert_eq!(queries.ask::<Double, i64>(Double(i)).unwrap(), i * 2);
    }
    assert!(
        t0.elapsed().as_millis() < 1500,
        "CQRS bus dispatch regression: {:?}",
        t0.elapsed()
    );
}
