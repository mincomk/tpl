use std::collections::HashMap;

use crate::*;

#[derive(Debug, Clone, Default)]
pub struct Solver {
    pub substitutions: HashMap<TypeVarId, Type>,
}

impl Solver {
    pub fn solve(&mut self, constraints: Vec<Constraint>) -> Result<(), TypeError> {
        for constraint in constraints {
            match constraint {
                Constraint::Equal(a, b) => self.unify(*a, *b)?,
            }
        }
        Ok(())
    }

    fn unify(&mut self, a: Type, b: Type) -> Result<(), TypeError> {
        match (a, b) {
            (Type::Int, Type::Int) => Ok(()),
            (Type::Str, Type::Str) => Ok(()),
            (Type::Func(a1, a2), Type::Func(b1, b2)) => {
                self.unify(*a1, *b1)?;
                self.unify(*a2, *b2)
            }
            (Type::Var(var_id), ty) | (ty, Type::Var(var_id)) => {
                if let Some(subst_ty) = self.substitutions.get(&var_id) {
                    self.unify(subst_ty.clone(), ty)
                } else {
                    self.substitutions.insert(var_id, ty);
                    Ok(())
                }
            }
            (Type::Tuple(a_types), Type::Tuple(b_types)) => {
                if a_types.len() != b_types.len() {
                    return Err(TypeError::MismatchedTypes(
                        Type::Tuple(a_types),
                        Type::Tuple(b_types),
                    ));
                }
                for (a_ty, b_ty) in a_types.into_iter().zip(b_types.into_iter()) {
                    self.unify(a_ty, b_ty)?;
                }
                Ok(())
            }
            (a, b) => Err(TypeError::MismatchedTypes(a, b)),
        }
    }
}
