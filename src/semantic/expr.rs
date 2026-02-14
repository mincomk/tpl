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
