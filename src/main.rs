use tpl::*;

fn main() {
    let p = Expr::Let {
        bindings: vec![
            (
                LHS::Normal("x".to_string()),
                Expr::LitStr("hello".to_string()),
            ),
            (
                LHS::Normal("y".to_string()),
                Expr::Tuple(vec![Expr::Var("x".to_string()), Expr::Var("x".to_string())]),
            ),
        ],
        body: Box::new(Expr::App {
            func: Box::new(Expr::Var("concat".to_string())),
            arg: Box::new(Expr::Var("y".to_string())),
        }),
    };

    let mut sym_table = SymbolTable::new();
    let to_uppercase_id = sym_table.add_extern_symbol(
        "concat".to_string(),
        Type::Func(
            Box::new(Type::Tuple(vec![Type::Str, Type::Str])),
            Box::new(Type::Str),
        ),
    );
    let resolved = resolve(&p, &mut sym_table).unwrap();

    println!("Resolved expression: {:#?}", resolved);
    println!("Symbol table: {:#?}", sym_table);

    let mut solver = Solver::default();
    solver.solve(sym_table.constraints).unwrap();

    println!("Substitutions: {:#?}", solver.substitutions);

    let mut runtime = Runtime::new();

    let r = eval(&mut runtime, resolved).unwrap();
    println!("Result: {:#?}", r);
}
