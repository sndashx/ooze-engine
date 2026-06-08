use crate::ast::{Expr, Program, Stmt, Value};
use crate::runtime::{Runtime, RuntimeValue};
use crate::stdlib::register_stdlib;
use std::collections::HashMap;
use thiserror::Error;

#[derive(Debug, Error, Clone)]
pub enum InterpreterError {
    #[error("runtime error: {0}")]
    RuntimeError(String),
    #[error("unknown variable: {0}")]
    UnknownVariable(String),
    #[error("type mismatch: {0}")]
    TypeMismatch(String),
    #[error("invalid operation: {0}")]
    InvalidOperation(String),
}

pub struct Interpreter {
    runtime: Runtime,
    natives: HashMap<
        String,
        fn(&mut Runtime, Vec<RuntimeValue>) -> Result<RuntimeValue, InterpreterError>,
    >,
}

impl Interpreter {
    pub fn new() -> Self {
        let mut interpreter = Self {
            runtime: Runtime::new(),
            natives: HashMap::new(),
        };
        register_stdlib(&mut interpreter);
        interpreter
    }

    pub fn interpret(&mut self, program: Program) -> Result<RuntimeValue, InterpreterError> {
        let mut last_value = RuntimeValue::Null;
        for stmt in program.stmts {
            self.execute_stmt(stmt)?;
            if let Some(ret) = self.runtime.return_value.clone() {
                return Ok(ret);
            }
            if !self.runtime.stack.is_empty() {
                last_value = self.runtime.pop();
            }
        }
        Ok(last_value)
    }

    pub fn register_native(
        &mut self,
        name: &str,
        func: fn(&mut Runtime, Vec<RuntimeValue>) -> Result<RuntimeValue, InterpreterError>,
    ) {
        self.natives.insert(name.to_string(), func);
    }

    fn execute_stmt(&mut self, stmt: Stmt) -> Result<(), InterpreterError> {
        match stmt {
            Stmt::Expr(expr) => {
                self.evaluate_expr(expr)?;
                Ok(())
            }
            Stmt::Assign { name, value } => {
                let val = self.evaluate_expr(*value)?;
                self.runtime.define(&name, val);
                Ok(())
            }
            Stmt::Tag { name, args, .. } => {
                let evaluated_args: Vec<RuntimeValue> = args
                    .into_iter()
                    .map(|e| self.evaluate_expr(e))
                    .collect::<Result<_, _>>()?;
                if let Some(native) = self.natives.get(&name) {
                    let result = native(&mut self.runtime, evaluated_args)?;
                    self.runtime.push(result);
                    Ok(())
                } else {
                    Err(InterpreterError::InvalidOperation(format!(
                        "unknown tag/function: {}",
                        name
                    )))
                }
            }
            Stmt::If {
                condition,
                then_branch,
                else_branch,
            } => {
                let cond = self.evaluate_expr(*condition)?;
                let truthy = matches!(cond, RuntimeValue::Bool(true));
                let else_empty = Vec::new();
                let branch = if truthy {
                    &then_branch
                } else {
                    else_branch.as_ref().unwrap_or(&else_empty)
                };
                for s in branch.iter() {
                    self.execute_stmt(s.clone())?;
                    if self.runtime.break_flag || self.runtime.continue_flag {
                        break;
                    }
                }
                Ok(())
            }
            Stmt::While { condition, body } => {
                loop {
                    let cond = self.evaluate_expr(*condition.clone())?;
                    if !matches!(cond, RuntimeValue::Bool(true)) {
                        break;
                    }
                    for s in body.iter() {
                        self.execute_stmt(s.clone())?;
                        if self.runtime.break_flag {
                            self.runtime.break_flag = false;
                            break;
                        }
                        if self.runtime.continue_flag {
                            self.runtime.continue_flag = false;
                            break;
                        }
                    }
                }
                Ok(())
            }
            Stmt::For { var, iter, body } => {
                let iterable = self.evaluate_expr(*iter)?;
                let list = match iterable {
                    RuntimeValue::List(v) => v,
                    _ => return Err(InterpreterError::TypeMismatch("FOR expects a list".into())),
                };
                for item in list {
                    self.runtime.define(&var, item);
                    for s in body.iter() {
                        self.execute_stmt(s.clone())?;
                        if self.runtime.break_flag {
                            self.runtime.break_flag = false;
                            break;
                        }
                        if self.runtime.continue_flag {
                            self.runtime.continue_flag = false;
                            break;
                        }
                    }
                }
                Ok(())
            }
            Stmt::Return(expr) => {
                let val = self.evaluate_expr(*expr)?;
                self.runtime.return_value = Some(val.clone());
                Ok(())
            }
            Stmt::Break => {
                self.runtime.break_flag = true;
                Ok(())
            }
            Stmt::Continue => {
                self.runtime.continue_flag = true;
                Ok(())
            }
        }
    }

    fn evaluate_expr(&mut self, expr: Expr) -> Result<RuntimeValue, InterpreterError> {
        match expr {
            Expr::Value(v) => self.value_to_runtime(v),
            Expr::Var(name) => self
                .runtime
                .get(&name)
                .ok_or_else(|| InterpreterError::UnknownVariable(name)),
            Expr::Assign { name, value } => {
                let val = self.evaluate_expr(*value)?;
                if !self.runtime.set(&name, val.clone()) {
                    self.runtime.define(&name, val.clone());
                }
                Ok(val)
            }
            Expr::Tag { name, args, .. } => {
                let evaluated_args: Vec<RuntimeValue> = args
                    .into_iter()
                    .map(|e| self.evaluate_expr(e))
                    .collect::<Result<Vec<_>, _>>()?;
                if let Some(native) = self.natives.get(&name) {
                    let result = native(&mut self.runtime, evaluated_args)?;
                    Ok(result)
                } else {
                    Err(InterpreterError::InvalidOperation(format!(
                        "unknown tag/function: {}",
                        name
                    )))
                }
            }
            Expr::List(exprs) => {
                let mut items = Vec::new();
                for e in exprs {
                    items.push(self.evaluate_expr(e)?);
                }
                Ok(RuntimeValue::List(items))
            }
            Expr::UnaryOp { op, expr } => {
                let val = self.evaluate_expr(*expr)?;
                match (op.as_str(), val) {
                    ("-", RuntimeValue::Number(n)) => Ok(RuntimeValue::Number(-n)),
                    ("!", RuntimeValue::Bool(b)) => Ok(RuntimeValue::Bool(!b)),
                    _ => Err(InterpreterError::InvalidOperation(format!(
                        "unsupported unary op {}",
                        op
                    ))),
                }
            }
            Expr::BinOp { left, op, right } => {
                let l = self.evaluate_expr(*left)?;
                let r = self.evaluate_expr(*right)?;
                match (op.as_str(), l, r) {
                    ("+", RuntimeValue::Number(a), RuntimeValue::Number(b)) => {
                        Ok(RuntimeValue::Number(a + b))
                    }
                    ("-", RuntimeValue::Number(a), RuntimeValue::Number(b)) => {
                        Ok(RuntimeValue::Number(a - b))
                    }
                    ("*", RuntimeValue::Number(a), RuntimeValue::Number(b)) => {
                        Ok(RuntimeValue::Number(a * b))
                    }
                    ("/", RuntimeValue::Number(a), RuntimeValue::Number(b)) => {
                        if b == 0.0 {
                            Err(InterpreterError::InvalidOperation(
                                "division by zero".into(),
                            ))
                        } else {
                            Ok(RuntimeValue::Number(a / b))
                        }
                    }
                    ("==", a, b) => Ok(RuntimeValue::Bool(a == b)),
                    ("!=", a, b) => Ok(RuntimeValue::Bool(a != b)),
                    ("<", RuntimeValue::Number(a), RuntimeValue::Number(b)) => {
                        Ok(RuntimeValue::Bool(a < b))
                    }
                    (">", RuntimeValue::Number(a), RuntimeValue::Number(b)) => {
                        Ok(RuntimeValue::Bool(a > b))
                    }
                    ("&&", RuntimeValue::Bool(a), RuntimeValue::Bool(b)) => {
                        Ok(RuntimeValue::Bool(a && b))
                    }
                    ("||", RuntimeValue::Bool(a), RuntimeValue::Bool(b)) => {
                        Ok(RuntimeValue::Bool(a || b))
                    }
                    _ => Err(InterpreterError::InvalidOperation(
                        "unsupported binary operation".into(),
                    )),
                }
            }
        }
    }

    fn value_to_runtime(&mut self, v: Value) -> Result<RuntimeValue, InterpreterError> {
        match v {
            Value::String(s) => Ok(RuntimeValue::String(s)),
            Value::Number(n) => Ok(RuntimeValue::Number(n)),
            Value::Bool(b) => Ok(RuntimeValue::Bool(b)),
            Value::Ident(id) => Ok(RuntimeValue::String(id)),
            Value::List(vals) => {
                let mut items = Vec::new();
                for val in vals {
                    items.push(self.value_to_runtime(val)?);
                }
                Ok(RuntimeValue::List(items))
            }
            Value::Block(stmts) => {
                self.runtime.enter_scope();
                for s in stmts {
                    self.execute_stmt(s)?;
                    if self.runtime.return_value.is_some() {
                        break;
                    }
                }
                let result = self.runtime.pop();
                self.runtime.exit_scope();
                Ok(result)
            }
            Value::Null => Ok(RuntimeValue::Null),
        }
    }
}

impl Default for Interpreter {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::Lexer;
    use crate::parser::Parser;

    #[test]
    fn test_simple_print() {
        let source = "[PRINT: \"hello\"]";
        let lex = Lexer::new(source);
        let parser = Parser::new(lex);
        let prog = parser.parse().unwrap();
        let mut interp = Interpreter::new();
        fn print_native(
            _rt: &mut Runtime,
            args: Vec<RuntimeValue>,
        ) -> Result<RuntimeValue, InterpreterError> {
            Ok(args.get(0).cloned().unwrap_or(RuntimeValue::Null))
        }
        interp.register_native("PRINT", print_native);
        let result = interp.interpret(prog).unwrap();
        assert_eq!(result, RuntimeValue::String("hello".into()));
    }
}
