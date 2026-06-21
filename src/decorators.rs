use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct ControllerMetadata {
    pub name: String,
    pub path: String,
    pub methods: Vec<MethodMetadata>,
}

#[derive(Debug, Clone)]
pub struct MethodMetadata {
    pub name: String,
    pub http_method: String,
    pub path: String,
    pub guards: Vec<String>,
    pub interceptors: Vec<String>,
    pub pipes: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct ServiceMetadata {
    pub name: String,
    pub scope: ServiceScope,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ServiceScope {
    Singleton,
    Transient,
    Request,
}

#[derive(Debug, Clone)]
pub struct ModuleMetadata {
    pub name: String,
    pub imports: Vec<String>,
    pub providers: Vec<String>,
    pub controllers: Vec<String>,
    pub exports: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct ParamMetadata {
    pub name: String,
    pub index: usize,
    pub param_type: ParamType,
    pub data: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ParamType {
    Body,
    Query,
    Param,
    Header,
    Context,
    Request,
    Response,
    Next,
}

pub struct MetadataStore {
    controller_metadata: HashMap<String, ControllerMetadata>,
    service_metadata: HashMap<String, ServiceMetadata>,
    module_metadata: HashMap<String, ModuleMetadata>,
}

impl MetadataStore {
    pub fn new() -> Self {
        Self {
            controller_metadata: HashMap::new(),
            service_metadata: HashMap::new(),
            module_metadata: HashMap::new(),
        }
    }

    pub fn register_controller(&mut self, metadata: ControllerMetadata) {
        self.controller_metadata
            .insert(metadata.name.clone(), metadata);
    }

    pub fn register_service(&mut self, metadata: ServiceMetadata) {
        self.service_metadata
            .insert(metadata.name.clone(), metadata);
    }

    pub fn register_module(&mut self, metadata: ModuleMetadata) {
        self.module_metadata.insert(metadata.name.clone(), metadata);
    }

    pub fn get_controller(&self, name: &str) -> Option<&ControllerMetadata> {
        self.controller_metadata.get(name)
    }

    pub fn get_service(&self, name: &str) -> Option<&ServiceMetadata> {
        self.service_metadata.get(name)
    }

    pub fn get_module(&self, name: &str) -> Option<&ModuleMetadata> {
        self.module_metadata.get(name)
    }

    pub fn all_controllers(&self) -> Vec<&ControllerMetadata> {
        self.controller_metadata.values().collect()
    }

    pub fn all_services(&self) -> Vec<&ServiceMetadata> {
        self.service_metadata.values().collect()
    }

    pub fn all_modules(&self) -> Vec<&ModuleMetadata> {
        self.module_metadata.values().collect()
    }
}

impl Default for MetadataStore {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_metadata_store() {
        let mut store = MetadataStore::new();

        let service = ServiceMetadata {
            name: "TestService".to_string(),
            scope: ServiceScope::Singleton,
        };

        store.register_service(service.clone());

        let retrieved = store.get_service("TestService");
        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap().name, "TestService");
    }
}
