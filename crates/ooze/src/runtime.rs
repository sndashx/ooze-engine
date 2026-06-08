use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum RuntimeValue {
    String(String),
    Number(f64),
    Bool(bool),
    List(Vec<RuntimeValue>),
    Func(String, Vec<String>, usize),
    NativeFn(String, usize),
    Null,
}

impl fmt::Display for RuntimeValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RuntimeValue::String(s) => write!(f, "{}", s),
            RuntimeValue::Number(n) => write!(f, "{}", n),
            RuntimeValue::Bool(b) => write!(f, "{}", b),
            RuntimeValue::List(items) => {
                write!(f, "[")?;
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}", item)?;
                }
                write!(f, "]")
            }
            RuntimeValue::Func(name, params, _) => {
                write!(f, "<fn {} ({} params)>", name, params.len())
            }
            RuntimeValue::NativeFn(name, _) => write!(f, "<native {}>", name),
            RuntimeValue::Null => write!(f, "null"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Environment {
    pub values: HashMap<String, RuntimeValue>,
    pub parent: Option<Box<Environment>>,
}

impl Environment {
    pub fn new() -> Self {
        Self {
            values: HashMap::new(),
            parent: None,
        }
    }

    pub fn with_parent(parent: Environment) -> Self {
        Self {
            values: HashMap::new(),
            parent: Some(Box::new(parent)),
        }
    }

    pub fn define(&mut self, name: &str, value: RuntimeValue) {
        self.values.insert(name.to_string(), value);
    }

    pub fn get(&self, name: &str) -> Option<RuntimeValue> {
        match self.values.get(name) {
            Some(v) => Some(v.clone()),
            None => self.parent.as_ref().and_then(|p| p.get(name)),
        }
    }

    pub fn set(&mut self, name: &str, value: RuntimeValue) -> bool {
        if self.values.contains_key(name) {
            self.values.insert(name.to_string(), value);
            true
        } else {
            match self.parent.as_mut() {
                Some(p) => p.set(name, value),
                None => false,
            }
        }
    }
}

impl Default for Environment {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug)]
pub struct Runtime {
    pub stack: Vec<RuntimeValue>,
    pub environment: Environment,
    pub call_stack: Vec<usize>,
    pub break_flag: bool,
    pub continue_flag: bool,
    pub return_value: Option<RuntimeValue>,
}

impl Runtime {
    pub fn new() -> Self {
        Self {
            stack: Vec::new(),
            environment: Environment::new(),
            call_stack: Vec::new(),
            break_flag: false,
            continue_flag: false,
            return_value: None,
        }
    }

    pub fn push(&mut self, value: RuntimeValue) {
        self.stack.push(value);
    }

    pub fn pop(&mut self) -> RuntimeValue {
        self.stack.pop().unwrap_or(RuntimeValue::Null)
    }

    pub fn define(&mut self, name: &str, value: RuntimeValue) {
        self.environment.define(name, value);
    }

    pub fn get(&self, name: &str) -> Option<RuntimeValue> {
        self.environment.get(name)
    }

    pub fn get_or_null(&self, name: &str) -> RuntimeValue {
        self.environment.get(name).unwrap_or(RuntimeValue::Null)
    }

    pub fn set(&mut self, name: &str, value: RuntimeValue) -> bool {
        self.environment.set(name, value)
    }

    pub fn enter_scope(&mut self) {
        let new_env =
            Environment::with_parent(std::mem::replace(&mut self.environment, Environment::new()));
        self.environment = new_env;
    }

    pub fn exit_scope(&mut self) {
        if let Some(parent) = self.environment.parent.take() {
            self.environment = *parent;
        }
    }
}

impl Default for Runtime {
    fn default() -> Self {
        Self::new()
    }
}
