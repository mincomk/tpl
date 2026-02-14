#[derive(Debug, Clone)]
pub enum AstLHS {
    Normal(String),
    TupleExtract(Vec<String>),
}

#[derive(Debug, Clone)]
pub enum ASTExpr {
    LitInt(i64),
    LitStr(String),
    Var(String),
    FuncDef {
        name: String,
        params: Vec<AstLHS>,
        body: Box<ASTExpr>,
    },
    FuncApp {
        func: Box<ASTExpr>,
        arg: Box<ASTExpr>,
    },
    Let {
        bindings: Vec<(String, ASTExpr)>,
        body: Box<ASTExpr>,
    },
    Tuple(Vec<ASTExpr>),
    Lambda {
        param: AstLHS,
        body: Box<ASTExpr>,
    },
}
