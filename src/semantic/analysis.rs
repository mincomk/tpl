use std::collections::HashMap;

use crate::*;

#[derive(Debug, Clone)]
pub struct SymbolInfo {
    pub id: SymbolId,
    pub type_id: TypeVarId,
}

#[derive(Debug, Clone)]
pub struct SymbolTable {
    pub symbols: Vec<HashMap<String, SymbolInfo>>,
    pub constraints: Vec<Constraint>,
    pub next_symbol_id: u32,
    pub next_type_id: u32,
}

impl SymbolTable {
    pub fn new() -> Self {
        SymbolTable {
            symbols: vec![HashMap::new()],
            constraints: vec![],
            next_symbol_id: 0,
            next_type_id: 0,
        }
    }

    pub fn enter_scope(&mut self) {
        self.symbols.push(HashMap::new());
    }

    pub fn exit_scope(&mut self) {
        self.symbols.pop();
    }

    pub fn add_extern_symbol(&mut self, name: String, ty: Type) -> SymbolId {
        let id = SymbolId(self.next_symbol_id);
        self.next_symbol_id += 1;
        let type_id = self.add_type_var();
        self.add_constraint(Constraint::equal_var_ty(type_id, ty));
        let info = SymbolInfo { id, type_id };
        self.symbols.last_mut().unwrap().insert(name, info.clone());
        id
    }

    pub fn add_symbol(&mut self, name: String, type_id: TypeVarId) -> SymbolId {
        let id = SymbolId(self.next_symbol_id);
        self.next_symbol_id += 1;
        let info = SymbolInfo { id, type_id };
        self.symbols.last_mut().unwrap().insert(name, info.clone());
        id
    }

    pub fn has_symbol(&self, name: &str) -> bool {
        for scope in self.symbols.iter().rev() {
            if scope.contains_key(name) {
                return true;
            }
        }
        false
    }

    pub fn add_constraint(&mut self, c: Constraint) {
        self.constraints.push(c);
    }

    pub fn add_type_var(&mut self) -> TypeVarId {
        let id = TypeVarId(self.next_type_id);
        self.next_type_id += 1;
        id
    }

    pub fn resolve_symbol(&self, name: &str) -> Option<SymbolInfo> {
        for scope in self.symbols.iter().rev() {
            if let Some(info) = scope.get(name) {
                return Some(info.clone());
            }
        }
        None
    }
}

pub fn resolve(expr: &Expr, sym_table: &mut SymbolTable) -> Result<Typed<ResolvedExpr>, TypeError> {
    match expr.clone() {
        Expr::LitStr(s) => {
            let type_id = sym_table.add_type_var();
            sym_table.add_constraint(Constraint::equal_var_ty(type_id, Type::Str));
            Ok(ResolvedExpr::LitStr(s).with_type(type_id))
        }
        Expr::LitInt(i) => {
            let type_id = sym_table.add_type_var();
            sym_table.add_constraint(Constraint::equal_var_ty(type_id, Type::Int));
            Ok(ResolvedExpr::LitInt(i).with_type(type_id))
        }
        Expr::Var(name) => {
            if let Some(info) = sym_table.resolve_symbol(&name) {
                let type_id = sym_table.add_type_var();
                sym_table.add_constraint(Constraint::equal_vars(type_id, info.type_id));
                Ok(ResolvedExpr::Var(info.id).with_type(type_id))
            } else {
                Err(TypeError::UnboundVariable(name))
            }
        }
        Expr::Lambda { param, body } => {
            sym_table.enter_scope();

            let param = parse_lhs(param, sym_table)?;

            let parsed_body = resolve(&body, sym_table)?;

            sym_table.exit_scope();

            let lambda_ty_id = sym_table.add_type_var();
            sym_table.add_constraint(Constraint::equal_var_ty(
                lambda_ty_id,
                Type::Func(
                    Type::Var(param.type_id).into(),
                    Type::Var(parsed_body.type_id).into(),
                ),
            ));

            Ok(ResolvedExpr::Lambda {
                param,
                body: parsed_body.into(),
            }
            .with_type(lambda_ty_id))
        }
        Expr::App { func, arg } => {
            let func_resolved = resolve(&func, sym_table)?;
            let arg_resolved = resolve(&arg, sym_table)?;

            let ret_type_id = sym_table.add_type_var();
            sym_table.add_constraint(Constraint::equal_var_ty(
                func_resolved.type_id.into(),
                Type::Func(
                    Type::Var(arg_resolved.type_id).into(),
                    Type::Var(ret_type_id).into(),
                )
                .into(),
            ));

            Ok(ResolvedExpr::App {
                func: Box::new(func_resolved),
                arg: Box::new(arg_resolved),
            }
            .with_type(ret_type_id))
        }
        Expr::Let { bindings, body } => {
            sym_table.enter_scope();

            let mut resolved_bindings = Vec::new();

            let resolved_lhs = bindings
                .iter()
                .map(|(lhs, _)| parse_lhs(lhs.clone(), sym_table))
                .collect::<Result<Vec<_>, TypeError>>()?;

            for ((_, rhs), lhs) in bindings.into_iter().zip(resolved_lhs.into_iter()) {
                let resolved_rhs = resolve(&rhs, sym_table)?;
                sym_table.add_constraint(Constraint::equal_vars(lhs.type_id, resolved_rhs.type_id));
                resolved_bindings.push((lhs, resolved_rhs));
            }

            let resolved_body = resolve(&body, sym_table)?;

            sym_table.exit_scope();

            let type_id = sym_table.add_type_var();
            sym_table.add_constraint(Constraint::equal_vars(type_id, resolved_body.type_id));

            Ok(ResolvedExpr::Let {
                bindings: resolved_bindings,
                body: Box::new(resolved_body),
            }
            .with_type(type_id))
        }
        Expr::Tuple(elements) => {
            let mut resolved_elements = Vec::new();
            let mut type_ids = Vec::new();

            for elem in elements {
                let resolved_elem = resolve(&elem, sym_table)?;
                type_ids.push(Type::Var(resolved_elem.type_id));
                resolved_elements.push(resolved_elem);
            }

            let tuple_type_id = sym_table.add_type_var();
            sym_table.add_constraint(Constraint::equal_var_ty(
                tuple_type_id,
                Type::Tuple(type_ids).into(),
            ));

            Ok(ResolvedExpr::Tuple(resolved_elements).with_type(tuple_type_id))
        }
    }
}

fn parse_lhs(lhs: LHS, sym_table: &mut SymbolTable) -> Result<Typed<ResolvedLHS>, TypeError> {
    match lhs {
        LHS::Normal(name) => {
            if sym_table.has_symbol(&name) {
                Err(TypeError::VariableAlreadyDefined(name))
            } else {
                let type_id = sym_table.add_type_var();
                let symbol_id = sym_table.add_symbol(name, type_id);
                Ok(ResolvedLHS::Normal(symbol_id).with_type(type_id))
            }
        }
        LHS::TupleExtract(sub_lhs) => {
            let mut resolved_sub_lhs = Vec::new();
            for sub in sub_lhs {
                resolved_sub_lhs.push(parse_lhs(sub, sym_table)?);
            }
            let tuple_type_id = sym_table.add_type_var();

            sym_table.add_constraint(Constraint::equal_var_ty(
                tuple_type_id,
                Type::Tuple(
                    resolved_sub_lhs
                        .iter()
                        .map(|lhs| Type::Var(lhs.type_id))
                        .collect(),
                ),
            ));

            Ok(ResolvedLHS::TupleExtract(resolved_sub_lhs).with_type(tuple_type_id))
        }
    }
}
