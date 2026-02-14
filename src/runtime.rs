use std::sync::Arc;

use crate::*;

pub trait ExternFunction {
    fn call(&self, arg: Value) -> Value;
}

#[derive(Clone)]
pub struct ExternFunctionWrapper {
    pub func: Arc<dyn ExternFunction>,
}

impl std::fmt::Debug for ExternFunctionWrapper {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ExternFunctionWrapper")
    }
}

impl<T> From<T> for ExternFunctionWrapper
where
    T: ExternFunction + 'static,
{
    fn from(func: T) -> Self {
        Self {
            func: Arc::new(func),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Value {
    Int(i64),
    Str(String),
    Lambda {
        param: Typed<ResolvedLHS>,
        body: Box<Typed<ResolvedExpr>>,
    },
    Tuple(Vec<Value>),
    Extern(ExternFunctionWrapper),
}

#[derive(Debug, Clone)]
pub struct Runtime {
    pub memory: HashMap<SymbolId, Value>,
}

impl Runtime {
    pub fn new() -> Self {
        Self {
            memory: HashMap::new(),
        }
    }
}

pub fn eval(runtime: &mut Runtime, expr: Typed<ResolvedExpr>) -> Result<Value, RuntimeError> {
    match expr.value {
        ResolvedExpr::LitInt(i) => Ok(Value::Int(i)),
        ResolvedExpr::LitStr(s) => Ok(Value::Str(s)),
        ResolvedExpr::Var(symbol_id) => runtime
            .memory
            .get(&symbol_id)
            .cloned()
            .ok_or(RuntimeError::UndefinedVariable(symbol_id)),
        ResolvedExpr::Lambda { param, body } => Ok(Value::Lambda { param, body }),
        ResolvedExpr::App { func, arg } => {
            let func_val = eval(runtime, *func)?;
            let arg_val = eval(runtime, *arg)?;
            match func_val {
                Value::Lambda { param, body } => {
                    eval_lhs(runtime, param, arg_val)?;
                    eval(runtime, *body)
                }
                Value::Extern(ext_func) => Ok(ext_func.func.call(arg_val)),
                _ => Err(RuntimeError::NotAFunction),
            }
        }
        ResolvedExpr::Let { bindings, body } => {
            for (lhs, rhs) in bindings {
                let rhs_val = eval(runtime, rhs)?;

                eval_lhs(runtime, lhs, rhs_val)?;
            }
            eval(runtime, *body)
        }
        ResolvedExpr::Tuple(exprs) => {
            let mut vals = Vec::new();
            for expr in exprs {
                vals.push(eval(runtime, expr)?);
            }
            Ok(Value::Tuple(vals))
        }
    }
}

fn eval_lhs(
    runtime: &mut Runtime,
    lhs: Typed<ResolvedLHS>,
    val: Value,
) -> Result<(), RuntimeError> {
    match lhs.value {
        ResolvedLHS::Normal(symbol_id) => {
            runtime.memory.insert(symbol_id, val);
            Ok(())
        }
        ResolvedLHS::TupleExtract(symbol_ids) => {
            if let Value::Tuple(vals) = val {
                if vals.len() != symbol_ids.len() {
                    return Err(RuntimeError::MismatchedTupleLength);
                }
                for (lhs, val) in symbol_ids.into_iter().zip(vals.into_iter()) {
                    eval_lhs(runtime, lhs, val)?;
                }
                Ok(())
            } else {
                Err(RuntimeError::ExpectedTuple)
            }
        }
    }
}
