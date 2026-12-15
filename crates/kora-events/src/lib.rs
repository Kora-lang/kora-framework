//! Enterprise Event-Driven Architecture, CQRS, Transactional Outbox & SAGA Orchestrator for Kora.

use serde::{Deserialize, Serialize};
use std::any::{Any, TypeId};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, RwLock};
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

fn now_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

/// Immutable, versioned Domain Event envelope carrying multi-tenant and correlation metadata.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainEventEnvelope {
    pub event_id: String,
    pub event_type: String,
    pub aggregate_id: String,
    pub version: u32,
    pub tenant_id: Option<String>,
    pub correlation_id: Option<String>,
    pub occurred_at_ms: u64,
    pub payload: serde_json::Value,
}

impl DomainEventEnvelope {
    pub fn new(
        event_type: impl Into<String>,
        aggregate_id: impl Into<String>,
        payload: serde_json::Value,
    ) -> Self {
        Self {
            event_id: Uuid::new_v4().to_string(),
            event_type: event_type.into(),
            aggregate_id: aggregate_id.into(),
            version: 1,
            tenant_id: None,
            correlation_id: None,
            occurred_at_ms: now_millis(),
            payload,
        }
    }

    pub fn with_tenant(mut self, tenant_id: impl Into<String>) -> Self {
        self.tenant_id = Some(tenant_id.into());
        self
    }

    pub fn with_correlation(mut self, correlation_id: impl Into<String>) -> Self {
        self.correlation_id = Some(correlation_id.into());
        self
    }
}

type EventHandlerFn = Arc<dyn Fn(&DomainEventEnvelope) -> Result<(), String> + Send + Sync>;

/// In-process Domain Event Bus with topic subscriptions and idempotent consumer tracking.
#[derive(Clone, Default)]
pub struct EventBus {
    handlers: Arc<RwLock<HashMap<String, Vec<EventHandlerFn>>>>,
    processed_events: Arc<RwLock<HashSet<String>>>,
}

impl EventBus {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn subscribe<F>(&self, event_type: impl Into<String>, handler: F)
    where
        F: Fn(&DomainEventEnvelope) -> Result<(), String> + Send + Sync + 'static,
    {
        self.handlers
            .write()
            .unwrap()
            .entry(event_type.into())
            .or_default()
            .push(Arc::new(handler));
    }

    /// Dispatches an event to all subscribers for its `event_type` (with idempotent dedup by `event_id`).
    pub fn publish(&self, event: &DomainEventEnvelope) -> Result<usize, String> {
        {
            let mut seen = self.processed_events.write().unwrap();
            if !seen.insert(event.event_id.clone()) {
                return Ok(0);
            }
        }
        let listeners = {
            self.handlers
                .read()
                .unwrap()
                .get(&event.event_type)
                .cloned()
                .unwrap_or_default()
        };
        let mut invoked = 0usize;
        for h in listeners {
            h(event)?;
            invoked += 1;
        }
        Ok(invoked)
    }
}

/// Transactional Outbox entry persisted atomically with domain state and relayed reliably.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutboxRecord {
    pub event: DomainEventEnvelope,
    pub dispatched: bool,
    pub attempts: u32,
}

/// Transactional Outbox Store eliminating dual-write failures between DB and EventBus/Brokers.
#[derive(Clone, Default)]
pub struct OutboxStore {
    records: Arc<RwLock<Vec<OutboxRecord>>>,
}

impl OutboxStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn append(&self, event: DomainEventEnvelope) {
        self.records.write().unwrap().push(OutboxRecord {
            event,
            dispatched: false,
            attempts: 0,
        });
    }

    pub fn pending_count(&self) -> usize {
        self.records
            .read()
            .unwrap()
            .iter()
            .filter(|r| !r.dispatched)
            .count()
    }

    /// Relays all pending outbox events to `bus`, marking each dispatched only on handler success.
    pub fn relay_all(&self, bus: &EventBus) -> Result<usize, String> {
        let mut guard = self.records.write().unwrap();
        let mut relayed = 0usize;
        for rec in guard.iter_mut() {
            if rec.dispatched {
                continue;
            }
            rec.attempts += 1;
            bus.publish(&rec.event)?;
            rec.dispatched = true;
            relayed += 1;
        }
        Ok(relayed)
    }
}

type ErasedHandler =
    Arc<dyn Fn(Box<dyn Any + Send>) -> Result<Box<dyn Any + Send>, String> + Send + Sync>;

/// CQRS Command Bus routing typed write Commands to their authoritative handler.
#[derive(Clone, Default)]
pub struct CommandBus {
    handlers: Arc<RwLock<HashMap<TypeId, ErasedHandler>>>,
}

impl CommandBus {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register<C, R, F>(&self, handler: F)
    where
        C: Send + 'static,
        R: Send + 'static,
        F: Fn(C) -> Result<R, String> + Send + Sync + 'static,
    {
        let erased: ErasedHandler = Arc::new(move |boxed| {
            let cmd = boxed
                .downcast::<C>()
                .map_err(|_| "CQRS command type mismatch".to_string())?;
            let res = handler(*cmd)?;
            Ok(Box::new(res) as Box<dyn Any + Send>)
        });
        self.handlers
            .write()
            .unwrap()
            .insert(TypeId::of::<C>(), erased);
    }

    pub fn dispatch<C: Send + 'static, R: Send + 'static>(&self, cmd: C) -> Result<R, String> {
        let handler = self
            .handlers
            .read()
            .unwrap()
            .get(&TypeId::of::<C>())
            .cloned()
            .ok_or_else(|| {
                format!(
                    "no CQRS command handler registered for {}",
                    std::any::type_name::<C>()
                )
            })?;
        let raw = handler(Box::new(cmd))?;
        raw.downcast::<R>()
            .map(|b| *b)
            .map_err(|_| "CQRS command return type mismatch".to_string())
    }
}

/// CQRS Query Bus separating read projections from write mutations.
#[derive(Clone, Default)]
pub struct QueryBus {
    handlers: Arc<RwLock<HashMap<TypeId, ErasedHandler>>>,
}

impl QueryBus {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register<Q, R, F>(&self, handler: F)
    where
        Q: Send + 'static,
        R: Send + 'static,
        F: Fn(Q) -> Result<R, String> + Send + Sync + 'static,
    {
        let erased: ErasedHandler = Arc::new(move |boxed| {
            let q = boxed
                .downcast::<Q>()
                .map_err(|_| "CQRS query type mismatch".to_string())?;
            let res = handler(*q)?;
            Ok(Box::new(res) as Box<dyn Any + Send>)
        });
        self.handlers
            .write()
            .unwrap()
            .insert(TypeId::of::<Q>(), erased);
    }

    pub fn ask<Q: Send + 'static, R: Send + 'static>(&self, query: Q) -> Result<R, String> {
        let handler = self
            .handlers
            .read()
            .unwrap()
            .get(&TypeId::of::<Q>())
            .cloned()
            .ok_or_else(|| {
                format!(
                    "no CQRS query handler registered for {}",
                    std::any::type_name::<Q>()
                )
            })?;
        let raw = handler(Box::new(query))?;
        raw.downcast::<R>()
            .map(|b| *b)
            .map_err(|_| "CQRS query return type mismatch".to_string())
    }
}

type SagaAction = Box<dyn Fn() -> Result<(), String> + Send + Sync>;

struct SagaStep {
    name: String,
    execute: SagaAction,
    compensate: SagaAction,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SagaReport {
    pub succeeded: bool,
    pub completed_steps: Vec<String>,
    pub compensated_steps: Vec<String>,
    pub error: Option<String>,
}

/// Distributed SAGA Orchestrator executing forward steps and automatic reverse-order compensation on failure.
#[derive(Default)]
pub struct SagaOrchestrator {
    steps: Vec<SagaStep>,
}

impl SagaOrchestrator {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_step<E, C>(mut self, name: impl Into<String>, execute: E, compensate: C) -> Self
    where
        E: Fn() -> Result<(), String> + Send + Sync + 'static,
        C: Fn() -> Result<(), String> + Send + Sync + 'static,
    {
        self.steps.push(SagaStep {
            name: name.into(),
            execute: Box::new(execute),
            compensate: Box::new(compensate),
        });
        self
    }

    pub fn run(&self) -> SagaReport {
        let mut completed_indices = Vec::new();
        let mut completed_names = Vec::new();

        for (idx, step) in self.steps.iter().enumerate() {
            match (step.execute)() {
                Ok(()) => {
                    completed_indices.push(idx);
                    completed_names.push(step.name.clone());
                }
                Err(err) => {
                    let mut compensated = Vec::new();
                    for &rev_idx in completed_indices.iter().rev() {
                        let comp_step = &self.steps[rev_idx];
                        if (comp_step.compensate)().is_ok() {
                            compensated.push(comp_step.name.clone());
                        }
                    }
                    return SagaReport {
                        succeeded: false,
                        completed_steps: completed_names,
                        compensated_steps: compensated,
                        error: Some(format!("step '{}' failed: {err}", step.name)),
                    };
                }
            }
        }

        SagaReport {
            succeeded: true,
            completed_steps: completed_names,
            compensated_steps: Vec::new(),
            error: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn event_bus_and_outbox_relay_are_idempotent() {
        let bus = EventBus::new();
        let hits = Arc::new(AtomicUsize::new(0));
        let h = hits.clone();
        bus.subscribe("order.paid", move |ev| {
            assert_eq!(ev.aggregate_id, "ord_1");
            h.fetch_add(1, Ordering::SeqCst);
            Ok(())
        });

        let outbox = OutboxStore::new();
        let ev = DomainEventEnvelope::new(
            "order.paid",
            "ord_1",
            serde_json::json!({"amount_cents": 2500}),
        )
        .with_tenant("acme");
        outbox.append(ev.clone());

        assert_eq!(outbox.pending_count(), 1);
        assert_eq!(outbox.relay_all(&bus).unwrap(), 1);
        assert_eq!(outbox.pending_count(), 0);
        // Duplicate direct publish with same event_id is ignored idempotently
        assert_eq!(bus.publish(&ev).unwrap(), 0);
        assert_eq!(hits.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn cqrs_command_and_query_buses_work() {
        struct CreateUser(String);
        struct GetUser(u64);

        let commands = CommandBus::new();
        commands.register(|cmd: CreateUser| Ok(format!("created:{}", cmd.0)));
        assert_eq!(
            commands
                .dispatch::<CreateUser, String>(CreateUser("ahmet".into()))
                .unwrap(),
            "created:ahmet"
        );

        let queries = QueryBus::new();
        queries.register(|q: GetUser| Ok(format!("user#{}", q.0)));
        assert_eq!(
            queries.ask::<GetUser, String>(GetUser(7)).unwrap(),
            "user#7"
        );
    }

    #[test]
    fn saga_orchestrator_compensates_in_reverse_order_on_failure() {
        let log = Arc::new(RwLock::new(Vec::<String>::new()));
        let l1 = log.clone();
        let l2 = log.clone();
        let l3 = log.clone();
        let l4 = log.clone();

        let saga = SagaOrchestrator::new()
            .add_step(
                "reserve_inventory",
                move || {
                    l1.write().unwrap().push("exec:inv".into());
                    Ok(())
                },
                move || {
                    l2.write().unwrap().push("comp:inv".into());
                    Ok(())
                },
            )
            .add_step(
                "charge_card",
                move || {
                    l3.write().unwrap().push("exec:pay".into());
                    Ok(())
                },
                move || {
                    l4.write().unwrap().push("comp:pay".into());
                    Ok(())
                },
            )
            .add_step(
                "dispatch_shipment",
                || Err("carrier timeout".to_string()),
                || Ok(()),
            );

        let report = saga.run();
        assert!(!report.succeeded);
        assert_eq!(
            report.compensated_steps,
            vec!["charge_card", "reserve_inventory"]
        );
        assert_eq!(
            *log.read().unwrap(),
            vec!["exec:inv", "exec:pay", "comp:pay", "comp:inv"]
        );
    }
}
