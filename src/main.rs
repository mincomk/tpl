use tpl::*;

struct Add;

impl ExternFunction for Add {
    fn call(&self, arg: Value) -> Value {
        if let Value::Tuple(args) = arg {
            if args.len() == 2 {
                if let (Value::Int(a), Value::Int(b)) = (&args[0], &args[1]) {
                    return Value::Int(a + b);
                }
            }
        }
        panic!("Invalid arguments for add");
    }
}

fn main() {
    let code = "let add = \\x y -> add2 (x, y) in add 3 4";

    let (_, ast) = parser::parser::parse_full(code).unwrap_or_else(|e| {
        panic!("Failed to parse code: {:?}", e);
    });

    let p = Expr::from(ast);

    let mut sym_table = SymbolTable::new();
    let add_id = sym_table.add_extern_symbol(
        "add2".to_string(),
        Type::Func(
            Box::new(Type::Tuple(vec![Type::Int, Type::Int])),
            Box::new(Type::Int),
        ),
    );
    let resolved = resolve(&p, &mut sym_table).unwrap();

    println!("Resolved expression: {:#?}", resolved);
    println!("Symbol table: {:#?}", sym_table);

    let mut solver = Solver::default();
    solver.solve(sym_table.constraints).unwrap();

    println!("Substitutions: {:#?}", solver.substitutions);

    let mut runtime = Runtime::new();
    runtime
        .memory
        .insert(add_id, Value::Extern(ExternFunctionWrapper::from(Add)));

    let r = eval(&mut runtime, resolved).unwrap();
    println!("Result: {:#?}", r);
}
