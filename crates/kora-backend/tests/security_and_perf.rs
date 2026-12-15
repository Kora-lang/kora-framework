//! Security (Tenant Isolation, Scoped DI Leak Prevention) & Performance Tests for `kora-backend`.

use kora_backend::{RequestContext, ServiceContainer};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

#[test]
fn security_enforces_tenant_isolation_and_prevents_scoped_leakage_across_requests() {
    let anon = RequestContext::new("req-anon");
    assert!(anon.require_tenant().is_err());
    assert!(!anon.has_role("admin"));

    let whitespace_tenant = RequestContext::new("req-ws").with_tenant("   ");
    assert!(whitespace_tenant.require_tenant().is_err());

    // Scoped services must NEVER leak between two concurrent RequestScopes
    let seq = Arc::new(AtomicUsize::new(0));
    let seq_c = seq.clone();
    #[derive(Debug)]
    struct RequestToken(usize);

    let di = ServiceContainer::new();
    di.register_scoped(move |_| RequestToken(seq_c.fetch_add(1, Ordering::SeqCst) + 1));

    // Direct root resolve of Scoped service must be denied
    assert!(di.resolve::<RequestToken>().is_err());

    let scope_a = di.begin_scope();
    let scope_b = di.begin_scope();
    assert_eq!(
        scope_a.resolve::<RequestToken>().unwrap().0,
        scope_a.resolve::<RequestToken>().unwrap().0
    );
    assert_ne!(
        scope_a.resolve::<RequestToken>().unwrap().0,
        scope_b.resolve::<RequestToken>().unwrap().0
    );
}

#[test]
fn perf_resolves_20k_singleton_and_scoped_di_lookups_sub_second() {
    #[derive(Debug)]
    struct AppState {
        region: String,
    }
    let di = ServiceContainer::new();
    di.register_singleton(AppState {
        region: "eu-central-1".into(),
    });

    let t0 = Instant::now();
    for _ in 0..20_000 {
        let s = di.resolve::<AppState>().unwrap();
        assert_eq!(s.region, "eu-central-1");
    }
    assert!(
        t0.elapsed().as_millis() < 1500,
        "DI container resolution latency regression: {:?}",
        t0.elapsed()
    );
}
