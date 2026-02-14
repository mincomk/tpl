use crate::parser::ast::{ASTExpr, AstLHS};

#[derive(Debug, Clone)]
pub enum LHS {
    TupleExtract(Vec<LHS>),
    Normal(String),
}

#[derive(Debug, Clone)]
pub enum Expr {
    LitStr(String),
    LitInt(i64),
    Var(String),
    Lambda {
        param: LHS,
        body: Box<Expr>,
    },
    App {
        func: Box<Expr>,
        arg: Box<Expr>,
    },
    Let {
        bindings: Vec<(LHS, Expr)>,
        body: Box<Expr>,
    },
    Tuple(Vec<Expr>),
}

impl From<AstLHS> for LHS {
    fn from(lhs: AstLHS) -> Self {
        match lhs {
            AstLHS::Normal(name) => LHS::Normal(name),
            AstLHS::TupleExtract(names) => {
                LHS::TupleExtract(names.into_iter().map(LHS::Normal).collect())
            }
        }
    }
}

impl From<ASTExpr> for Expr {
    fn from(expr: ASTExpr) -> Self {
        match expr {
            ASTExpr::LitInt(n) => Expr::LitInt(n),
            ASTExpr::LitStr(s) => Expr::LitStr(s),
            ASTExpr::Var(name) => Expr::Var(name),
            ASTExpr::FuncApp { func, arg } => Expr::App {
                func: Box::new((*func).into()),
                arg: Box::new((*arg).into()),
            },
            ASTExpr::Let { bindings, body } => Expr::Let {
                bindings: bindings
                    .into_iter()
                    .map(|(lhs, val)| {
                        (
                            match lhs {
                                AstLHS::Normal(name) => LHS::Normal(name),
                                AstLHS::TupleExtract(names) => {
                                    LHS::TupleExtract(names.into_iter().map(LHS::Normal).collect())
                                }
                            },
                            val.into(),
                        )
                    })
                    .collect(),
                body: Box::new((*body).into()),
            },
            ASTExpr::Tuple(exprs) => Expr::Tuple(exprs.into_iter().map(|e| e.into()).collect()),
            ASTExpr::Lambda { param, body } => Expr::Lambda {
                param: param.into(),
                body: Box::new((*body).into()),
            },
        }
    }
}
