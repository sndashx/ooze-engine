//! OOZE - Original Operational Expression Engine
//! A Turing-complete language for the post-humanist feudal life simulation.

pub mod token;
pub mod lexer;
pub mod ast;
pub mod parser;
pub mod interpreter;
pub mod runtime;
pub mod stdlib;

pub use token::{Token, TokenType, Span};
pub use lexer::Lexer;
pub use ast::{Expr, Stmt, Program, Value};
pub use parser::Parser;
pub use interpreter::{Interpreter, InterpreterError};
pub use runtime::{Runtime, Environment, RuntimeValue};
pub use stdlib::register_stdlib;