//! Kora Unified Backend Application Platform.
//!
//! Combines a type-safe Dependency Injection Container (Singleton, Transient, Scoped),
//! Multi-Tenant RequestContext propagation, Startup/Shutdown Lifecycle Hooks,
//! Controller mounting, and Graceful Shutdown HTTP hosting over `kora-http`.

use std::any::{Any, TypeId};
use std::collections::{HashMap, HashSet};
use std::future::Future;
use std::net::SocketAddr;
use std::pin::Pin;
use std::sync::{Arc, RwLock};

pub use kora_http::{
    ApiError, ApiResponse, ApiVersion, Controller, KoraApp, PageRequest, PageResponse, RouteGroup,
    RouteInfo,
};

type AnyArc = Arc<dyn Any + Send + Sync>;
type FactoryFn = Arc<dyn Fn(&ServiceContainer) -> AnyArc + Send + Sync>;
type LifecycleHook = Box<dyn Fn() -> Pin<Box<dyn Future<Output = Result<(), String>> + Send>> + Send + Sync>;

#[derive(Clone)]
enum Binding {
    Singleton(AnyArc),
    Transient(FactoryFn),
    Scoped(FactoryFn),
}

/// Type-safe Dependency Injection Container supporting Singleton, Transient, and Scoped lifetimes.
#[derive(Clone, Default)]
pub struct ServiceContainer {
    bindings: Arc<RwLock<HashMap<TypeId, Binding>>>,
}

impl ServiceContainer {
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a shared application-wide singleton instance.
    pub fn register_singleton<T: Send + Sync + 'static>(&self, instance: T) -> &Self {
        self.bindings
            .write()
            .unwrap()
            .insert(TypeId::of::<T>(), Binding::Singleton(Arc::new(instance)));
        self
    }

    /// Registers a transient factory creating a fresh `Arc<T>` on every resolution.
    pub fn register_transient<T, F>(&self, factory: F) -> &Self
    where
        T: Send + Sync + 'static,
        F: Fn(&ServiceContainer) -> T + Send + Sync + 'static,
    {
        let f: FactoryFn = Arc::new(move |c| Arc::new(factory(c)));
        self.bindings
            .write()
            .unwrap()
            .insert(TypeId::of::<T>(), Binding::Transient(f));
        self
    }

    /// Registers a scoped factory resolved once per `RequestScope` (e.g. per-request Unit of Work).
    pub fn register_scoped<T, F>(&self, factory: F) -> &Self
    where
        T: Send + Sync + 'static,
        F: Fn(&ServiceContainer) -> T + Send + Sync + 'static,
    {
        let f: FactoryFn = Arc::new(move |c| Arc::new(factory(c)));
        self.bindings
            .write()
            .unwrap()
            .insert(TypeId::of::<T>(), Binding::Scoped(f));
        self
    }

    /// Resolves a singleton or transient dependency directly from the root container.
    pub fn resolve<T: Send + Sync + 'static>(&self) -> Result<Arc<T>, String> {
        let binding = {
            self.bindings
                .read()
                .unwrap()
                .get(&TypeId::of::<T>())
                .cloned()
        };
        match binding {
            Some(Binding::Singleton(inst)) => inst
                .downcast::<T>()
                .map_err(|_| format!("DI type mismatch for {}", std::any::type_name::<T>())),
            Some(Binding::Transient(factory)) => factory(self)
                .downcast::<T>()
                .map_err(|_| format!("DI transient mismatch for {}", std::any::type_name::<T>())),
            Some(Binding::Scoped(_)) => Err(format!(
                "service '{}' has Scoped lifetime; resolve it through RequestScope::resolve()",
                std::any::type_name::<T>()
            )),
            None => Err(format!(
                "service '{}' is not registered in ServiceContainer",
                std::any::type_name::<T>()
            )),
        }
    }

    /// Creates an isolated per-request DI scope sharing singletons while caching scoped instances.
    pub fn begin_scope(&self) -> RequestScope {
        RequestScope {
            root: self.clone(),
            scoped_cache: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub fn is_registered<T: 'static>(&self) -> bool {
        self.bindings
            .read()
            .unwrap()
            .contains_key(&TypeId::of::<T>())
    }
}

/// Per-request Dependency Injection scope caching `Scoped` services for the life of one request.
#[derive(Clone)]
pub struct RequestScope {
    root: ServiceContainer,
    scoped_cache: Arc<RwLock<HashMap<TypeId, AnyArc>>>,
}

impl RequestScope {
    pub fn resolve<T: Send + Sync + 'static>(&self) -> Result<Arc<T>, String> {
        let ty = TypeId::of::<T>();
        if let Some(cached) = self.scoped_cache.read().unwrap().get(&ty).cloned() {
            return cached
                .downcast::<T>()
                .map_err(|_| format!("scoped DI mismatch for {}", std::any::type_name::<T>()));
        }

        let binding = { self.root.bindings.read().unwrap().get(&ty).cloned() };
        match binding {
            Some(Binding::Scoped(factory)) => {
                let created = factory(&self.root);
                self.scoped_cache
                    .write()
                    .unwrap()
                    .insert(ty, created.clone());
                created
                    .downcast::<T>()
                    .map_err(|_| format!("scoped DI mismatch for {}", std::any::type_name::<T>()))
            }
            _ => self.root.resolve::<T>(),
        }
    }
}

/// Propagated request context holding multi-tenant identity, correlation/trace IDs, and auth principal.
#[derive(Debug, Clone)]
pub struct RequestContext {
    pub request_id: String,
    pub correlation_id: String,
    pub traceparent: Option<String>,
    pub tenant_id: Option<String>,
    pub principal_id: Option<String>,
    pub roles: HashSet<String>,
    pub permissions: HashSet<String>,
}

impl RequestContext {
    pub fn new(request_id: impl Into<String>) -> Self {
        let id = request_id.into();
        Self {
            correlation_id: id.clone(),
            request_id: id,
            traceparent: None,
            tenant_id: None,
            principal_id: None,
            roles: HashSet::new(),
            permissions: HashSet::new(),
        }
    }

    pub fn with_correlation_id(mut self, id: impl Into<String>) -> Self {
        self.correlation_id = id.into();
        self
    }

    pub fn with_tenant(mut self, tenant_id: impl Into<String>) -> Self {
        self.tenant_id = Some(tenant_id.into());
        self
    }

    pub fn with_principal(
        mut self,
        principal_id: impl Into<String>,
        roles: impl IntoIterator<Item = String>,
        permissions: impl IntoIterator<Item = String>,
    ) -> Self {
        self.principal_id = Some(principal_id.into());
        self.roles = roles.into_iter().collect();
        self.permissions = permissions.into_iter().collect();
        self
    }

    pub fn has_role(&self, role: &str) -> bool {
        self.roles.contains(role)
    }

    pub fn has_permission(&self, perm: &str) -> bool {
        self.permissions.contains(perm)
    }

    pub fn require_tenant(&self) -> Result<&str, ApiError> {
        self.tenant_id
            .as_deref()
            .filter(|t| !t.trim().is_empty())
            .ok_or_else(|| ApiError::Forbidden("missing required tenant context".to_string()))
    }
}

/// Unified Backend Application combining DI Container, Lifecycle Hooks, Controllers, and HTTP Hosting.
pub struct BackendApplication {
    container: ServiceContainer,
    http: KoraApp,
    startup_hooks: Vec<LifecycleHook>,
    shutdown_hooks: Vec<LifecycleHook>,
}

impl Default for BackendApplication {
    fn default() -> Self {
        Self::new()
    }
}

impl BackendApplication {
    pub fn new() -> Self {
        Self {
            container: ServiceContainer::new(),
            http: KoraApp::new(),
            startup_hooks: Vec::new(),
            shutdown_hooks: Vec::new(),
        }
    }

    pub fn with_info(mut self, title: impl Into<String>, version: impl Into<String>) -> Self {
        self.http = self.http.with_info(title, version);
        self
    }

    pub fn provide_singleton<T: Send + Sync + 'static>(self, instance: T) -> Self {
        self.container.register_singleton(instance);
        self
    }

    pub fn provide_transient<T, F>(self, factory: F) -> Self
    where
        T: Send + Sync + 'static,
        F: Fn(&ServiceContainer) -> T + Send + Sync + 'static,
    {
        self.container.register_transient(factory);
        self
    }

    pub fn provide_scoped<T, F>(self, factory: F) -> Self
    where
        T: Send + Sync + 'static,
        F: Fn(&ServiceContainer) -> T + Send + Sync + 'static,
    {
        self.container.register_scoped(factory);
        self
    }

    pub fn container(&self) -> &ServiceContainer {
        &self.container
    }

    /// Registers an async startup hook executed before the server binds its socket.
    pub fn on_startup<F, Fut>(mut self, hook: F) -> Self
    where
        F: Fn() -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<(), String>> + Send + 'static,
    {
        self.startup_hooks
            .push(Box::new(move || Box::pin(hook())));
        self
    }

    /// Registers an async shutdown hook executed in reverse (LIFO) order during graceful shutdown.
    pub fn on_shutdown<F, Fut>(mut self, hook: F) -> Self
    where
        F: Fn() -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<(), String>> + Send + 'static,
    {
        self.shutdown_hooks
            .push(Box::new(move || Box::pin(hook())));
        self
    }

    pub fn controller<C: Controller>(mut self, ctrl: C) -> Self {
        self.http = self.http.controller(ctrl);
        self
    }

    pub fn group<F>(mut self, prefix: &str, configure: F) -> Self
    where
        F: FnOnce(RouteGroup) -> RouteGroup,
    {
        self.http = self.http.group(prefix, configure);
        self
    }

    pub fn get<H, T>(mut self, path: &str, handler: H) -> Self
    where
        H: kora_http::Handler<T, ()>,
        T: 'static,
    {
        self.http = self.http.get(path, handler);
        self
    }

    pub fn post<H, T>(mut self, path: &str, handler: H) -> Self
    where
        H: kora_http::Handler<T, ()>,
        T: 'static,
    {
        self.http = self.http.post(path, handler);
        self
    }

    pub fn routes(&self) -> &[RouteInfo] {
        self.http.routes()
    }

    pub fn generate_openapi_spec(&self) -> String {
        self.http.generate_openapi_spec()
    }

    pub async fn run_startup_hooks(&self) -> Result<(), String> {
        for hook in &self.startup_hooks {
            hook().await?;
        }
        Ok(())
    }

    pub async fn run_shutdown_hooks(&self) -> Result<(), String> {
        for hook in self.shutdown_hooks.iter().rev() {
            hook().await?;
        }
        Ok(())
    }

    pub fn into_router(self) -> kora_http::Router {
        self.http.into_router()
    }

    /// Runs startup hooks, serves HTTP until `shutdown_signal` fires, drains in-flight requests,
    /// and executes shutdown hooks in LIFO order.
    pub async fn listen_graceful<F>(
        self,
        addr: SocketAddr,
        shutdown_signal: F,
    ) -> Result<(), Box<dyn std::error::Error>>
    where
        F: Future<Output = ()> + Send + 'static,
    {
        self.run_startup_hooks().await?;
        let shutdown_hooks = self.shutdown_hooks;
        let http = self.http;
        http.listen_with_shutdown(addr, shutdown_signal).await?;
        for hook in shutdown_hooks.iter().rev() {
            hook().await?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn di_container_supports_singleton_transient_and_scoped_lifetimes() {
        let counter = Arc::new(AtomicUsize::new(0));
        let c1 = counter.clone();
        let c2 = counter.clone();

        #[derive(Debug)]
        struct Config {
            env: String,
        }
        #[derive(Debug)]
        struct TransientId(usize);
        #[derive(Debug)]
        struct ScopedUnitOfWork(usize);

        let di = ServiceContainer::new();
        di.register_singleton(Config {
            env: "prod".to_string(),
        });
        di.register_transient(move |_| TransientId(c1.fetch_add(1, Ordering::SeqCst) + 1));
        di.register_scoped(move |_| ScopedUnitOfWork(c2.fetch_add(1, Ordering::SeqCst) + 1));

        assert_eq!(di.resolve::<Config>().unwrap().env, "prod");
        let t1 = di.resolve::<TransientId>().unwrap();
        let t2 = di.resolve::<TransientId>().unwrap();
        assert_ne!(t1.0, t2.0);
        // Scoped cannot be resolved without a RequestScope
        assert!(di.resolve::<ScopedUnitOfWork>().is_err());

        let req_scope = di.begin_scope();
        let s1 = req_scope.resolve::<ScopedUnitOfWork>().unwrap();
        let s2 = req_scope.resolve::<ScopedUnitOfWork>().unwrap();
        assert_eq!(s1.0, s2.0);

        let next_scope = di.begin_scope();
        let s3 = next_scope.resolve::<ScopedUnitOfWork>().unwrap();
        assert_ne!(s1.0, s3.0);
    }

    #[tokio::test]
    async fn backend_application_runs_startup_and_lifo_shutdown_hooks() {
        let events = Arc::new(RwLock::new(Vec::<String>::new()));
        let e1 = events.clone();
        let e2 = events.clone();
        let e3 = events.clone();

        let app = BackendApplication::new()
            .with_info("Kora Orders", "1.0.0")
            .on_startup(move || {
                let e = e1.clone();
                async move {
                    e.write().unwrap().push("startup:db".to_string());
                    Ok(())
                }
            })
            .on_shutdown(move || {
                let e = e2.clone();
                async move {
                    e.write().unwrap().push("shutdown:db".to_string());
                    Ok(())
                }
            })
            .on_shutdown(move || {
                let e = e3.clone();
                async move {
                    e.write().unwrap().push("shutdown:http".to_string());
                    Ok(())
                }
            });

        app.run_startup_hooks().await.unwrap();
        app.run_shutdown_hooks().await.unwrap();

        let log = events.read().unwrap().clone();
        assert_eq!(log, vec!["startup:db", "shutdown:http", "shutdown:db"]);
    }

    #[test]
    fn request_context_enforces_tenant_and_permissions() {
        let anon = RequestContext::new("req-1");
        assert!(anon.require_tenant().is_err());

        let ctx = RequestContext::new("req-2")
            .with_tenant("tenant-acme")
            .with_principal(
                "user-7",
                vec!["admin".to_string()],
                vec!["orders:write".to_string()],
            );
        assert_eq!(ctx.require_tenant().unwrap(), "tenant-acme");
        assert!(ctx.has_role("admin"));
        assert!(ctx.has_permission("orders:write"));
    }
}
