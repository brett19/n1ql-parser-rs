//! Abstract syntax tree.
//!
//! `expr` holds the expression AST (Phase 3); `stmt` holds the statement AST
//! (Phase 4, currently SELECT). All nodes are plain syntactic data — no
//! Formalize, no value system — shaped so a formalizer can be bolted on later.

pub mod expr;
pub mod stmt;

pub use expr::{BinOp, Expr, IsKind};
pub use stmt::{
    Binding, FromTerm, Group, GroupTerm, IndexRef, JoinHint, JoinOp, JoinPredicate, JoinType,
    Projection, ResultTerm, SelectBody, SelectStmt, SetOp, SimpleFromTerm, SortTerm, Statement,
    Subselect, UseClause, WithBinding,
};
