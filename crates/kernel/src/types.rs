//! HOL types: type variables and applications of declared type operators.

use crate::MAX_DEPTH;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::sync::Arc;

/// Interned-by-sharing name of a variable, constant, type variable or type operator.
pub type Name = Arc<str>;

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Type(Arc<TypeNode>);

#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct TypeNode {
    kind: TypeKind,
    /// Nesting depth (saturating). Types deeper than `MAX_DEPTH` are rejected by every rule.
    depth: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum TypeKind {
    Var(Name),
    App(Name, Vec<Type>),
}

impl Type {
    pub fn var(name: &str) -> Type {
        Type(Arc::new(TypeNode {
            kind: TypeKind::Var(name.into()),
            depth: 1,
        }))
    }

    pub fn app(op: &str, args: Vec<Type>) -> Type {
        Type::app_named(op.into(), args)
    }

    fn app_named(op: Name, args: Vec<Type>) -> Type {
        let depth = args
            .iter()
            .map(|a| a.0.depth)
            .max()
            .unwrap_or(0)
            .saturating_add(1);
        Type(Arc::new(TypeNode {
            kind: TypeKind::App(op, args),
            depth,
        }))
    }

    pub fn bool() -> Type {
        Type::app("bool", Vec::new())
    }

    pub fn fun(dom: Type, cod: Type) -> Type {
        Type::app("fun", vec![dom, cod])
    }

    pub fn kind(&self) -> &TypeKind {
        &self.0.kind
    }

    pub fn is_bool(&self) -> bool {
        matches!(&self.0.kind, TypeKind::App(op, args) if &**op == "bool" && args.is_empty())
    }

    /// `(domain, codomain)` if this is a function type.
    pub fn dest_fun(&self) -> Option<(&Type, &Type)> {
        match &self.0.kind {
            TypeKind::App(op, args) if &**op == "fun" && args.len() == 2 => {
                Some((&args[0], &args[1]))
            }
            _ => None,
        }
    }

    pub fn tyvars(&self, out: &mut BTreeSet<Name>) {
        match &self.0.kind {
            TypeKind::Var(v) => {
                out.insert(v.clone());
            }
            TypeKind::App(_, args) => args.iter().for_each(|a| a.tyvars(out)),
        }
    }

    /// Simultaneous instantiation of type variables.
    pub fn subst(&self, theta: &BTreeMap<Name, Type>) -> Type {
        match &self.0.kind {
            TypeKind::Var(v) => theta.get(v).cloned().unwrap_or_else(|| self.clone()),
            TypeKind::App(op, args) => {
                Type::app_named(op.clone(), args.iter().map(|a| a.subst(theta)).collect())
            }
        }
    }

    /// Extend `theta` so that `self[theta] == ty`, treating `self` as a pattern.
    pub(crate) fn matches(&self, ty: &Type, theta: &mut BTreeMap<Name, Type>) -> bool {
        match (&self.0.kind, &ty.0.kind) {
            (TypeKind::Var(v), _) => match theta.get(v) {
                Some(bound) => bound == ty,
                None => {
                    theta.insert(v.clone(), ty.clone());
                    true
                }
            },
            (TypeKind::App(p, pargs), TypeKind::App(q, qargs)) => {
                p == q
                    && pargs.len() == qargs.len()
                    && pargs.iter().zip(qargs).all(|(a, b)| a.matches(b, theta))
            }
            _ => false,
        }
    }

    pub(crate) fn too_deep(&self) -> bool {
        self.0.depth > MAX_DEPTH
    }
}

impl fmt::Debug for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.0.kind {
            TypeKind::Var(v) => write!(f, "'{v}"),
            TypeKind::App(op, args) if args.is_empty() => write!(f, "{op}"),
            TypeKind::App(op, args) => {
                if let Some((a, b)) = self.dest_fun() {
                    return write!(f, "({a:?} -> {b:?})");
                }
                write!(f, "({op}")?;
                for a in args {
                    write!(f, " {a:?}")?;
                }
                write!(f, ")")
            }
        }
    }
}
