use crate::*;

#[derive(Debug, Clone)]
pub enum Type {
    Int,
    Str,
    Tuple(Vec<Type>),
    Func(Box<Type>, Box<Type>),
    Var(TypeVarId),
}

#[derive(Debug, Clone)]
pub enum ResolvedLHS {
    TupleExtract(Vec<Typed<ResolvedLHS>>),
    Normal(SymbolId),
}

#[derive(Debug, Clone)]
pub enum ResolvedExpr {
    LitInt(i64),
    LitStr(String),
    Lambda {
        param: Typed<ResolvedLHS>,
        body: Box<Typed<ResolvedExpr>>,
    },
    Var(SymbolId),
    App {
        func: Box<Typed<ResolvedExpr>>,
        arg: Box<Typed<ResolvedExpr>>,
    },
    Let {
        bindings: Vec<(Typed<ResolvedLHS>, Typed<ResolvedExpr>)>,
        body: Box<Typed<ResolvedExpr>>,
    },
    Tuple(Vec<Typed<ResolvedExpr>>),
}

impl ResolvedExpr {
    pub fn with_type(self, type_id: TypeVarId) -> Typed<ResolvedExpr> {
        Typed {
            value: self,
            type_id,
        }
    }
}

impl ResolvedLHS {
    pub fn with_type(self, type_id: TypeVarId) -> Typed<ResolvedLHS> {
        Typed {
            value: self,
            type_id,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Typed<T> {
    pub value: T,
    pub type_id: TypeVarId,
}

#[derive(Debug, Clone)]
pub enum Constraint {
    Equal(Box<Type>, Box<Type>),
}

impl Constraint {
    pub fn equal_vars(a: TypeVarId, b: TypeVarId) -> Self {
        Constraint::Equal(Type::Var(a).into(), Type::Var(b).into())
    }

    pub fn equal_var_ty(a: TypeVarId, b: Type) -> Self {
        Constraint::Equal(Type::Var(a).into(), b.into())
    }
}
