use crate::{Interpreter, InterpreterError, Runtime, RuntimeValue};

fn print_native(
    _rt: &mut Runtime,
    args: Vec<RuntimeValue>,
) -> Result<RuntimeValue, InterpreterError> {
    Ok(args.get(0).cloned().unwrap_or(RuntimeValue::Null))
}

pub fn register_stdlib(interpreter: &mut Interpreter) {
    interpreter.register_native("PRINT", print_native);
}
