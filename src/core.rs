use axum::Router;
use axum::extract::Extension;
use axum::http::Request;
use axum::response::Response;
use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

pub trait Injectable: Send + Sync + 'static {
    fn construct(registry: &ProviderRegistry) -> Arc<Self>;
}

#[derive(Clone)]
pub struct ProviderEntry {
    pub type_id: TypeId,
    pub type_name: &'static str,
    pub factory: Arc<dyn Fn(&ProviderRegistry) -> Arc<dyn Any + Send + Sync> + Send + Sync>,
    pub global: bool,
}

impl ProviderEntry {
    pub fn new<T: Injectable>() -> Self {
        Self {
            type_id: TypeId::of::<T>(),
            type_name: std::any::type_name::<T>(),
            factory: Arc::new(|registry| {
                let instance: Arc<T> = T::construct(registry);
                instance as Arc<dyn Any + Send + Sync>
            }),
            global: false,
        }
    }

    pub fn new_global<T: Injectable>() -> Self {
        let mut entry = Self::new::<T>();
        entry.global = true;
        entry
    }
}

pub struct ControllerEntry {
    pub type_id: TypeId,
    pub type_name: &'static str,
    pub prefix: Option<&'static str>,
    pub register_fn: Box<dyn Fn(Router) -> Router + Send + Sync>,
}

impl ControllerEntry {
    pub fn new<T: Controller + Routes>() -> Self {
        Self {
            type_id: TypeId::of::<T>(),
            type_name: std::any::type_name::<T>(),
            prefix: T::prefix(),
            register_fn: Box::new(|router| <T as Routes>::register_routes(router)),
        }
    }
}

pub struct ModuleEntry {
    pub type_id: TypeId,
    pub type_name: &'static str,
    pub global: bool,
    pub build_fn: Box<
        dyn Fn() -> (
                Vec<ProviderEntry>,
                Vec<ControllerEntry>,
                Vec<ModuleEntry>,
                Vec<MiddlewareEntry>,
            ) + Send
            + Sync,
    >,
}

impl ModuleEntry {
    pub fn new<T: Module>() -> Self {
        Self {
            type_id: TypeId::of::<T>(),
            type_name: std::any::type_name::<T>(),
            global: false,
            build_fn: Box::new(|| {
                (
                    T::providers(),
                    T::controllers(),
                    T::imports(),
                    T::middleware(),
                )
            }),
        }
    }
}

pub struct MiddlewareEntry {
    pub type_id: TypeId,
    pub type_name: &'static str,
    pub apply_fn: Box<dyn Fn(&ProviderRegistry, Router) -> Router + Send + Sync>,
}

impl MiddlewareEntry {
    pub fn new<T: NestMiddleware>() -> Self {
        Self {
            type_id: TypeId::of::<T>(),
            type_name: std::any::type_name::<T>(),
            apply_fn: Box::new(|registry, router| {
                let middleware = T::construct(registry);
                middleware.apply_middleware(router)
            }),
        }
    }
}

pub struct GuardEntry {
    pub type_id: TypeId,
    pub type_name: &'static str,
    pub check_fn: Arc<dyn Fn(&Request<axum::body::Body>, &ProviderRegistry) -> bool + Send + Sync>,
}

impl GuardEntry {
    pub fn new<T: Guard>() -> Self {
        Self {
            type_id: TypeId::of::<T>(),
            type_name: std::any::type_name::<T>(),
            check_fn: Arc::new(|req, registry| {
                let guard = T::construct(registry);
                guard.can_activate(req, registry)
            }),
        }
    }
}

pub struct InterceptorEntry {
    pub type_id: TypeId,
    pub type_name: &'static str,
    pub apply_fn: Arc<
        dyn Fn(Request<axum::body::Body>, &ProviderRegistry) -> Request<axum::body::Body>
            + Send
            + Sync,
    >,
}

impl InterceptorEntry {
    pub fn new<T: Interceptor>() -> Self {
        Self {
            type_id: TypeId::of::<T>(),
            type_name: std::any::type_name::<T>(),
            apply_fn: Arc::new(|req, registry| {
                let interceptor = T::construct(registry);
                interceptor.intercept(req, registry)
            }),
        }
    }
}

pub struct PipeEntry {
    pub type_id: TypeId,
    pub type_name: &'static str,
    pub transform_fn: Arc<
        dyn Fn(&serde_json::Value, &ProviderRegistry) -> Result<serde_json::Value, String>
            + Send
            + Sync,
    >,
}

impl PipeEntry {
    pub fn new<T: Pipe>() -> Self {
        Self {
            type_id: TypeId::of::<T>(),
            type_name: std::any::type_name::<T>(),
            transform_fn: Arc::new(|value, registry| {
                let pipe = T::construct(registry);
                pipe.transform(value, registry)
            }),
        }
    }
}

pub struct ExceptionFilterEntry {
    pub type_id: TypeId,
    pub type_name: &'static str,
    pub catch_fn: Arc<dyn Fn(&dyn std::error::Error, &ProviderRegistry) -> Response + Send + Sync>,
}

impl ExceptionFilterEntry {
    pub fn new<T: ExceptionFilter>() -> Self {
        Self {
            type_id: TypeId::of::<T>(),
            type_name: std::any::type_name::<T>(),
            catch_fn: Arc::new(|error, registry| {
                let filter = T::construct(registry);
                filter.catch(error, registry)
            }),
        }
    }
}

pub struct ProviderRegistry {
    instances: RwLock<HashMap<TypeId, Arc<dyn Any + Send + Sync>>>,
    factories: HashMap<TypeId, Arc<dyn Fn(&ProviderRegistry) -> Arc<dyn Any + Send + Sync> + Send + Sync>>,
}

impl Default for ProviderRegistry {
    fn default() -> Self {
        Self {
            instances: RwLock::new(HashMap::new()),
            factories: HashMap::new(),
        }
    }
}

impl ProviderRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register_instance<T: Send + Sync + 'static>(&self, instance: T) {
        let mut instances = self.instances.write().unwrap();
        instances.insert(TypeId::of::<T>(), Arc::new(instance));
    }

    pub fn register_factory<T: Injectable>(&mut self) {
        self.factories.insert(
            TypeId::of::<T>(),
            Arc::new(|registry| {
                let instance: Arc<T> = T::construct(registry);
                instance as Arc<dyn Any + Send + Sync>
            }),
        );
    }

    pub fn get<T: Injectable>(&self) -> Arc<T> {
        let type_id = TypeId::of::<T>();

        {
            let instances = self.instances.read().unwrap();
            if let Some(val) = instances.get(&type_id) {
                if let Some(instance) = val.downcast_ref::<Arc<T>>() {
                    return instance.clone();
                }
            }
        }

        if let Some(factory) = self.factories.get(&type_id) {
            let val = factory(self);
            if let Some(instance) = val.downcast_ref::<Arc<T>>() {
                let arc_instance = instance.clone();
                {
                    let mut instances = self.instances.write().unwrap();
                    instances.insert(type_id, val);
                }
                return arc_instance;
            }
        }

        let instance = T::construct(self);
        {
            let mut instances = self.instances.write().unwrap();
            instances.insert(type_id, instance.clone());
        }
        instance
    }

    pub fn has<T: 'static>(&self) -> bool {
        {
            let instances = self.instances.read().unwrap();
            if instances.contains_key(&TypeId::of::<T>()) {
                return true;
            }
        }
        self.factories.contains_key(&TypeId::of::<T>())
    }
}

pub trait Controller: Send + Sync + 'static {
    fn prefix() -> Option<&'static str>;
}

pub trait Routes: Send + Sync + 'static {
    fn register_routes(router: Router) -> Router;
}

pub trait Module: Send + Sync + 'static {
    fn controllers() -> Vec<ControllerEntry>;
    fn providers() -> Vec<ProviderEntry>;
    fn imports() -> Vec<ModuleEntry>;
    fn middleware() -> Vec<MiddlewareEntry> {
        Vec::new()
    }
    fn guards() -> Vec<GuardEntry> {
        Vec::new()
    }
    fn interceptors() -> Vec<InterceptorEntry> {
        Vec::new()
    }
    fn pipes() -> Vec<PipeEntry> {
        Vec::new()
    }
    fn exception_filters() -> Vec<ExceptionFilterEntry> {
        Vec::new()
    }
}

pub trait NestMiddleware: Send + Sync + 'static {
    fn construct(registry: &ProviderRegistry) -> Arc<Self>;

    async fn handle(&self, request: axum::extract::Request, next: axum::middleware::Next) -> axum::response::Response;

    fn apply_middleware(self: Arc<Self>, router: Router) -> Router;
}

pub trait Guard: Send + Sync + 'static {
    fn construct(registry: &ProviderRegistry) -> Arc<Self>;

    fn can_activate(
        &self,
        request: &Request<axum::body::Body>,
        registry: &ProviderRegistry,
    ) -> bool;
}

pub trait Interceptor: Send + Sync + 'static {
    fn construct(registry: &ProviderRegistry) -> Arc<Self>;

    fn intercept(
        &self,
        request: Request<axum::body::Body>,
        registry: &ProviderRegistry,
    ) -> Request<axum::body::Body>;
}

pub trait Pipe: Send + Sync + 'static {
    fn construct(registry: &ProviderRegistry) -> Arc<Self>;

    fn transform(
        &self,
        value: &serde_json::Value,
        registry: &ProviderRegistry,
    ) -> Result<serde_json::Value, String>;
}

pub trait ExceptionFilter: Send + Sync + 'static {
    fn construct(registry: &ProviderRegistry) -> Arc<Self>;

    fn catch(&self, error: &dyn std::error::Error, registry: &ProviderRegistry) -> Response;
}

fn collect_providers_recursive(
    module: &ModuleEntry,
    factories: &mut HashMap<TypeId, Arc<dyn Fn(&ProviderRegistry) -> Arc<dyn Any + Send + Sync> + Send + Sync>>,
    global_providers: &mut Vec<ProviderEntry>,
) {
    let (_, _, imports, _) = (module.build_fn)();
    for import in imports {
        collect_providers_recursive(&import, factories, global_providers);
    }

    let (providers, _, _, _) = (module.build_fn)();
    for provider in providers {
        if provider.global {
            global_providers.push(provider.clone());
        }
        factories.insert(provider.type_id, provider.factory);
    }
}

fn collect_controllers_recursive(module: &ModuleEntry, controllers: &mut Vec<ControllerEntry>) {
    let (_, _, imports, _) = (module.build_fn)();
    for import in imports {
        collect_controllers_recursive(&import, controllers);
    }

    let (_, module_controllers, _, _) = (module.build_fn)();
    controllers.extend(module_controllers);
}

fn collect_middleware_recursive(module: &ModuleEntry, middleware: &mut Vec<MiddlewareEntry>) {
    let (_, _, imports, _) = (module.build_fn)();
    for import in imports {
        collect_middleware_recursive(&import, middleware);
    }

    let (_, _, _, module_middleware) = (module.build_fn)();
    middleware.extend(module_middleware);
}

pub fn build_router<M: Module>() -> Router {
    let mut factories: HashMap<
        TypeId,
        Arc<dyn Fn(&ProviderRegistry) -> Arc<dyn Any + Send + Sync> + Send + Sync>,
    > = HashMap::new();
    let mut controllers: Vec<ControllerEntry> = Vec::new();
    let mut middleware: Vec<MiddlewareEntry> = Vec::new();
    let mut global_providers: Vec<ProviderEntry> = Vec::new();

    let root_module = ModuleEntry::new::<M>();

    collect_providers_recursive(&root_module, &mut factories, &mut global_providers);

    collect_controllers_recursive(&root_module, &mut controllers);

    collect_middleware_recursive(&root_module, &mut middleware);

    let registry = ProviderRegistry {
        instances: RwLock::new(HashMap::new()),
        factories,
    };
    let registry = Arc::new(registry);

    let mut router = Router::new();
    for controller in controllers {
        if let Some(prefix) = controller.prefix {
            if !prefix.is_empty() {
                let sub_router = (controller.register_fn)(Router::new());
                router = router.nest(prefix, sub_router);
            } else {
                router = (controller.register_fn)(router);
            }
        } else {
            router = (controller.register_fn)(router);
        }
    }

    for mw_entry in middleware {
        router = (mw_entry.apply_fn)(&registry, router);
    }

    router = router.layer(Extension(registry));

    router
}
