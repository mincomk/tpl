use crate::{SymbolId, Type};

#[derive(Debug, Clone)]
pub enum TypeError {
    UnboundVariable(String),
    VariableAlreadyDefined(String),
    MismatchedTypes(Type, Type),
}

#[derive(Debug, Clone)]
pub enum RuntimeError {
    UnboundVariable(String),
    TypeError(TypeError),
    UndefinedVariable(SymbolId),
    NotAFunction,
    MismatchedTupleLength,
    ExpectedTuple,
}
