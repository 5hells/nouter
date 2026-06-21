use serde_json::Value;
use std::sync::Arc;

use crate::core::ProviderRegistry;

pub trait Pipe: Send + Sync + 'static {
    fn transform(&self, value: &Value, registry: &ProviderRegistry) -> Result<Value, String>;
}

pub struct PipeExecutor {
    pipes: Vec<Arc<dyn Pipe>>,
}

impl PipeExecutor {
    pub fn new(pipes: Vec<Arc<dyn Pipe>>) -> Self {
        Self { pipes }
    }

    pub fn execute(&self, mut value: Value, registry: &ProviderRegistry) -> Result<Value, String> {
        for pipe in &self.pipes {
            value = pipe.transform(&value, registry)?;
        }
        Ok(value)
    }
}

pub struct ValidationPipe {
    pub whitelist: bool,
    pub forbid_non_whitelisted: bool,
    pub schema: Option<Value>,
}

impl ValidationPipe {
    pub fn new(schema: Option<Value>) -> Self {
        Self {
            whitelist: true,
            forbid_non_whitelisted: false,
            schema,
        }
    }

    pub fn whitelist(mut self, whitelist: bool) -> Self {
        self.whitelist = whitelist;
        self
    }

    pub fn forbid_non_whitelisted(mut self, forbid: bool) -> Self {
        self.forbid_non_whitelisted = forbid;
        self
    }

    fn perform_whitelist(&self, value: &Value, schema_obj: &Value) -> Value {
        if let (Value::Object(mut map), Some(Value::Object(props))) =
            (value.clone(), schema_obj.get("properties"))
        {
            map.retain(|key, _| props.contains_key(key));
            Value::Object(map)
        } else {
            value.clone()
        }
    }
}

impl Pipe for ValidationPipe {
    fn transform(&self, value: &Value, _registry: &ProviderRegistry) -> Result<Value, String> {
        let Some(ref schema_json) = self.schema else {
            return Ok(value.clone());
        };

        let validator = jsonschema::Validator::new(schema_json)
            .map_err(|e| format!("Invalid JSON schema compilation: {}", e))?;

        if let Err(error) = validator.validate(value) {
            return Err(format!("Validation failed: {}", error));
        }

        if self.whitelist {
            if self.forbid_non_whitelisted {
                if let (Value::Object(map), Some(Value::Object(props))) =
                    (value, schema_json.get("properties"))
                {
                    for key in map.keys() {
                        if !props.contains_key(key) {
                            return Err(format!(
                                "Validation failed: property '{}' should not exist",
                                key
                            ));
                        }
                    }
                }
            }
            return Ok(self.perform_whitelist(value, schema_json));
        }

        Ok(value.clone())
    }
}

pub struct ParseIntPipe {
    pub optional: bool,
}

impl ParseIntPipe {
    pub fn new() -> Self {
        Self { optional: false }
    }

    pub fn optional(mut self, optional: bool) -> Self {
        self.optional = optional;
        self
    }
}

impl Pipe for ParseIntPipe {
    fn transform(&self, value: &Value, _registry: &ProviderRegistry) -> Result<Value, String> {
        match value {
            Value::Number(n) if n.is_i64() || n.is_u64() => Ok(value.clone()),
            Value::String(s) => s
                .parse::<i64>()
                .map(|n| Value::Number(n.into()))
                .map_err(|e| format!("Parsing failed (numeric integer string expected): {}", e)),
            Value::Null if self.optional => Ok(Value::Null),
            Value::Null => Err("Validation failed: missing required integer value".to_string()),
            _ => Err("Validation failed: expected integer or numeric integer string".to_string()),
        }
    }
}

pub struct ParseFloatPipe {
    pub optional: bool,
}

impl ParseFloatPipe {
    pub fn new() -> Self {
        Self { optional: false }
    }

    pub fn optional(mut self, optional: bool) -> Self {
        self.optional = optional;
        self
    }
}

impl Pipe for ParseFloatPipe {
    fn transform(&self, value: &Value, _registry: &ProviderRegistry) -> Result<Value, String> {
        match value {
            Value::Number(_) => Ok(value.clone()),
            Value::String(s) => s
                .parse::<f64>()
                .map(|f| {
                    serde_json::Number::from_f64(f)
                        .map(Value::Number)
                        .unwrap_or(Value::Null)
                })
                .map_err(|e| format!("Parsing failed (numeric float string expected): {}", e)),
            Value::Null if self.optional => Ok(Value::Null),
            Value::Null => Err("Validation failed: missing required float value".to_string()),
            _ => Err("Validation failed: expected float or numeric float string".to_string()),
        }
    }
}

pub struct ParseBoolPipe {
    pub optional: bool,
}

impl ParseBoolPipe {
    pub fn new() -> Self {
        Self { optional: false }
    }

    pub fn optional(mut self, optional: bool) -> Self {
        self.optional = optional;
        self
    }
}

impl Pipe for ParseBoolPipe {
    fn transform(&self, value: &Value, _registry: &ProviderRegistry) -> Result<Value, String> {
        match value {
            Value::Bool(_) => Ok(value.clone()),
            Value::String(s) => match s.to_lowercase().as_str() {
                "true" | "1" | "yes" => Ok(Value::Bool(true)),
                "false" | "0" | "no" => Ok(Value::Bool(false)),
                _ => Err("Validation failed: invalid boolean string representation".to_string()),
            },
            Value::Number(n) => {
                if n.as_i64() == Some(1) {
                    Ok(Value::Bool(true))
                } else if n.as_i64() == Some(0) {
                    Ok(Value::Bool(false))
                } else {
                    Err("Validation failed: numeric boolean must be 0 or 1".to_string())
                }
            }
            Value::Null if self.optional => Ok(Value::Null),
            Value::Null => Err("Validation failed: missing required boolean value".to_string()),
            _ => Err("Validation failed: expected boolean conversion compatible type".to_string()),
        }
    }
}

pub struct ParseUUIDPipe {
    pub version: Option<u8>,
}

impl ParseUUIDPipe {
    pub fn new() -> Self {
        Self { version: None }
    }

    pub fn enforce_version(mut self, version: u8) -> Self {
        self.version = Some(version);
        self
    }
}

impl Pipe for ParseUUIDPipe {
    fn transform(&self, value: &Value, _registry: &ProviderRegistry) -> Result<Value, String> {
        let Value::String(s) = value else {
            return Err("Validation failed: UUID string expected".to_string());
        };

        let parsed_uuid = uuid::Uuid::parse_str(s)
            .map_err(|e| format!("Validation failed: invalid UUID syntax ({})", e))?;

        if let Some(v) = self.version {
            if parsed_uuid.get_version_num() != v as usize {
                return Err(format!("Validation failed: UUID version {} is expected", v));
            }
        }

        Ok(value.clone())
    }
}

pub struct DefaultValuePipe {
    default_value: Value,
}

impl DefaultValuePipe {
    pub fn new(default: Value) -> Self {
        Self {
            default_value: default,
        }
    }
}

impl Pipe for DefaultValuePipe {
    fn transform(&self, value: &Value, _registry: &ProviderRegistry) -> Result<Value, String> {
        match value {
            Value::Null => Ok(self.default_value.clone()),
            _ => Ok(value.clone()),
        }
    }
}

pub struct ParseArrayPipe {
    inner_pipe: Arc<dyn Pipe>,
    separator: Option<char>,
}

impl ParseArrayPipe {
    pub fn new(inner_pipe: Arc<dyn Pipe>) -> Self {
        Self {
            inner_pipe,
            separator: None,
        }
    }

    pub fn split_with(mut self, separator: char) -> Self {
        self.separator = Some(separator);
        self
    }
}

impl Pipe for ParseArrayPipe {
    fn transform(&self, value: &Value, registry: &ProviderRegistry) -> Result<Value, String> {
        let raw_items = match value {
            Value::Array(arr) => arr.clone(),
            Value::String(s) => {
                if let Some(sep) = self.separator {
                    s.split(sep)
                        .map(|part| Value::String(part.trim().to_string()))
                        .collect()
                } else {
                    return Err("Validation failed: expected an array structure".to_string());
                }
            }
            _ => return Err("Validation failed: array or delimited string expected".to_string()),
        };

        let mut transformed_items = Vec::with_capacity(raw_items.len());
        for (index, item) in raw_items.iter().enumerate() {
            let processed = self
                .inner_pipe
                .transform(item, registry)
                .map_err(|err| format!("Array tracking error at index [{}]: {}", index, err))?;
            transformed_items.push(processed);
        }

        Ok(Value::Array(transformed_items))
    }
}
