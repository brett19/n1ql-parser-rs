//! Statement AST (Phase 4).
//!
//! Currently covers SELECT (fullselect): projections, FROM with joins/nest/
//! unnest, WITH/LET, WHERE, GROUP BY/HAVING/LETTING, ORDER BY, LIMIT/OFFSET, and
//! set operations. DML (INSERT/UPSERT/UPDATE/DELETE/MERGE) and DDL are later.
//!
//! Plain syntactic data — no Formalize. Faithful to the `algebra` shapes the
//! grammar builds, but simplified where the Go actions do semantic dispatch
//! (e.g. a FROM term keeps its parsed expression rather than being pre-sorted
//! into keyspace/expression/subquery term kinds).

use super::expr::{CollBinding, Expr};

/// Grammar helper: build an identifier/field chain from path parts.
pub fn path_to_expr(parts: Vec<String>) -> Expr {
    let mut it = parts.into_iter();
    let mut e = Expr::Identifier {
        name: it.next().unwrap_or_default(),
        icase: false,
    };
    for p in it {
        e = Expr::Field {
            expr: Box::new(e),
            name: p,
            icase: false,
        };
    }
    e
}

/// Grammar helper: assemble a fullselect from its optional clauses.
pub fn mk_select(
    with: Option<Vec<WithBinding>>,
    body: SelectBody,
    order_by: Option<Vec<SortTerm>>,
    limit: Option<Expr>,
    offset: Option<Expr>,
) -> Box<SelectStmt> {
    Box::new(SelectStmt {
        with: with.unwrap_or_default(),
        body,
        order_by: order_by.unwrap_or_default(),
        limit,
        offset,
    })
}

// The variants mirror the Go AST's statement structs inline, so their sizes
// vary widely (a bare `Savepoint(String)` vs. a full `Merge(MergeStmt)`).
// `parse_statement` always returns `Box<Statement>`, so the enum lives behind a
// single heap indirection regardless; boxing individual variants to equalize
// sizes would add indirection everywhere for no real benefit.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq)]
pub enum Statement {
    Select(SelectStmt),
    /// INSERT (upsert=false) / UPSERT (upsert=true).
    Insert(InsertStmt),
    Explain(Box<Statement>),
    Advise(Box<Statement>),
    Prepare {
        name: Option<String>,
        force: bool,
        save: bool,
        stmt: Box<Statement>,
    },
    Execute {
        expr: Expr,
        using: Option<Expr>,
    },
    ExecuteFunction {
        name: Vec<String>,
        args: Vec<Expr>,
    },
    Update(UpdateStmt),
    Delete(DeleteStmt),
    Merge(MergeStmt),

    // --- DDL ---
    CreateIndex(CreateIndexStmt),
    DropIndex(DropIndexStmt),
    CreateScope {
        scope: KeyspaceRef,
        if_not_exists: bool,
    },
    DropScope {
        scope: KeyspaceRef,
        if_exists: bool,
    },
    CreateCollection {
        keyspace: KeyspaceRef,
        if_not_exists: bool,
        with: Option<Expr>,
    },
    DropCollection {
        keyspace: KeyspaceRef,
        if_exists: bool,
    },
    CreateFunction(CreateFunctionStmt),
    DropFunction {
        name: Vec<String>,
        if_exists: bool,
    },
    CreateSequence {
        name: Vec<String>,
        if_not_exists: bool,
        options: Vec<SeqOption>,
    },
    DropSequence {
        name: Vec<String>,
        if_exists: bool,
    },
    AlterSequence {
        name: Vec<String>,
        options: Vec<SeqOption>,
    },
    CreateGroup {
        name: String,
        if_not_exists: bool,
    },
    DropGroup {
        name: String,
        if_exists: bool,
    },
    AlterGroup {
        name: String,
    },

    // --- statistics / infer ---
    UpdateStatistics {
        keyspace: KeyspaceRef,
        target: StatTarget,
        with: Option<Expr>,
    },
    Infer {
        keyspace: KeyspaceRef,
        with: Option<Expr>,
    },
    /// `INFER <expr> [WITH ...]` (n1ql.y:861 `INFER expr`) — the keyspace target
    /// is an arbitrary expression (e.g. a parameter or object literal).
    InferExpr {
        expr: Expr,
        with: Option<Expr>,
    },

    /// `ALTER [VECTOR] INDEX name ON keyspace [USING ...] WITH ...`
    AlterIndex {
        keyspace: KeyspaceRef,
        name: String,
        vector: bool,
        using: Option<String>,
        with: Expr,
    },
    /// `BUILD INDEX ON keyspace (exprs) [USING ...]`
    BuildIndex {
        keyspace: KeyspaceRef,
        exprs: Vec<Expr>,
        using: Option<String>,
    },

    /// `FLUSH|TRUNCATE COLLECTION keyspace`
    FlushCollection { keyspace: KeyspaceRef },
    /// `EXPLAIN FUNCTION name`
    ExplainFunction { name: Vec<String> },

    // --- users / buckets ---
    /// `CREATE USER name [opts]` (opts parsed but not retained)
    CreateUser { user: String, if_not_exists: bool },
    /// `ALTER USER name [opts]`
    AlterUser { user: String },
    /// `DROP USER name`
    DropUser { user: String, if_exists: bool },
    /// `CREATE BUCKET|DATABASE name [WITH ...]`
    CreateBucket { name: String, if_not_exists: bool, with: Option<Expr> },
    /// `ALTER BUCKET|DATABASE name WITH ...`
    AlterBucket { name: String, with: Expr },
    /// `DROP BUCKET|DATABASE name`
    DropBucket { name: String, if_exists: bool },

    // --- access control ---
    /// `GRANT roles [ON keyspaces] TO [USER[S]|GROUP[S]] targets`
    Grant {
        roles: Vec<String>,
        keyspaces: Vec<KeyspaceRef>,
        targets: Vec<String>,
        groups: bool,
    },
    /// `REVOKE roles [ON keyspaces] FROM [USER[S]|GROUP[S]] targets`
    Revoke {
        roles: Vec<String>,
        keyspaces: Vec<KeyspaceRef>,
        targets: Vec<String>,
        groups: bool,
    },

    // --- transactions ---
    StartTransaction,
    CommitTransaction,
    RollbackTransaction {
        savepoint: Option<String>,
    },
    SetTransactionIsolation,
    Savepoint(String),
}

/// A sequence option (`START WITH x`, `INCREMENT BY x`, `CYCLE`, `CACHE x`, ...).
/// `value` is `None` for valueless options (e.g. `CYCLE`, `NO CACHE`).
#[derive(Debug, Clone, PartialEq)]
pub struct SeqOption {
    pub name: String,
    pub value: Option<Expr>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum StatTarget {
    Terms(Vec<Expr>),
    DeleteTerms(Vec<Expr>),
    DeleteAll,
    Index(Vec<Expr>),
    IndexAll,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CreateIndexStmt {
    pub name: Option<String>,
    pub primary: bool,
    pub vector: bool,
    pub keyspace: KeyspaceRef,
    pub keys: Vec<IndexKey>,
    pub if_not_exists: bool,
    pub where_: Option<Expr>,
    pub using: Option<String>,
    pub with: Option<Expr>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct IndexKey {
    pub expr: Expr,
    pub all: bool,
    pub distinct: bool,
    pub attrs: Vec<IndexKeyAttr>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IndexKeyAttr {
    Asc,
    Desc,
    Missing,
    Vector,
    DenseVector,
    SparseVector,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DropIndexStmt {
    pub keyspace: KeyspaceRef,
    pub name: Option<String>,
    pub primary: bool,
    pub vector: bool,
    pub if_exists: bool,
    pub using: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CreateFunctionStmt {
    pub name: Vec<String>,
    pub or_replace: bool,
    pub if_not_exists: bool,
    pub params: FuncParams,
    pub body: FuncBody,
}

#[derive(Debug, Clone, PartialEq)]
pub enum FuncParams {
    Varargs,
    Named(Vec<String>),
}

#[derive(Debug, Clone, PartialEq)]
pub enum FuncBody {
    Inline(Expr),
    Javascript {
        code: String,
        library: Option<String>,
    },
    Golang {
        object: String,
        library: String,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct UpdateStmt {
    pub keyspace: KeyspaceRef,
    pub use_clause: Option<UseClause>,
    pub lets: Vec<Binding>,
    pub set: Vec<SetTerm>,
    pub unset: Vec<UnsetTerm>,
    pub where_: Option<Expr>,
    pub limit: Option<Expr>,
    pub returning: Option<Projection>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SetTerm {
    pub path: Expr,
    pub value: Expr,
    pub update_for: Option<UpdateFor>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct UnsetTerm {
    pub path: Expr,
    pub update_for: Option<UpdateFor>,
}

/// `FOR <bindings> [, <bindings>]... [WHEN <cond>] END` array-update clause.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateFor {
    pub dimensions: Vec<Vec<CollBinding>>,
    pub when: Option<Expr>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DeleteStmt {
    pub keyspace: KeyspaceRef,
    pub use_clause: Option<UseClause>,
    pub lets: Vec<Binding>,
    pub where_: Option<Expr>,
    pub limit: Option<Expr>,
    pub offset: Option<Expr>,
    pub returning: Option<Projection>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MergeStmt {
    pub keyspace: KeyspaceRef,
    pub use_clause: Option<UseClause>,
    pub source: SimpleFromTerm,
    pub on_key: bool,
    pub on: Expr,
    pub lets: Vec<Binding>,
    pub actions: MergeActions,
    pub limit: Option<Expr>,
    pub returning: Option<Projection>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct MergeActions {
    pub update: Option<MergeUpdate>,
    pub delete: Option<MergeDelete>,
    pub insert: Option<MergeInsert>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MergeUpdate {
    pub set: Vec<SetTerm>,
    pub unset: Vec<UnsetTerm>,
    pub where_: Option<Expr>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MergeDelete {
    pub where_: Option<Expr>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MergeInsert {
    pub key: Option<Expr>,
    pub value: Expr,
    pub options: Option<Expr>,
    pub where_: Option<Expr>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct InsertStmt {
    pub upsert: bool,
    pub keyspace: KeyspaceRef,
    pub source: InsertSource,
    pub returning: Option<Projection>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum InsertSource {
    Values(Vec<ValuesPair>),
    Select {
        key: Expr,
        value: Option<Expr>,
        options: Option<Expr>,
        select: Box<SelectStmt>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct ValuesPair {
    pub key: Expr,
    pub value: Expr,
    pub options: Option<Expr>,
}

/// Target keyspace of a DML statement: a (possibly dotted) path with optional
/// alias, or a parameter expression.
#[derive(Debug, Clone, PartialEq)]
pub struct KeyspaceRef {
    pub namespace: Option<String>,
    pub path: Vec<String>,
    pub alias: Option<String>,
    pub param: Option<Expr>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SelectStmt {
    pub with: Vec<WithBinding>,
    pub body: SelectBody,
    pub order_by: Vec<SortTerm>,
    pub limit: Option<Expr>,
    pub offset: Option<Expr>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SelectBody {
    Select(Box<Subselect>),
    /// `( <fullselect> )` used as a set-operation term.
    Subquery(Box<SelectStmt>),
    SetOp {
        left: Box<SelectBody>,
        op: SetOp,
        right: Box<SelectBody>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetOp {
    Union,
    UnionAll,
    Intersect,
    IntersectAll,
    Except,
    ExceptAll,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Subselect {
    pub projection: Projection,
    pub from: Option<FromTerm>,
    pub lets: Vec<Binding>,
    pub where_: Option<Expr>,
    pub group: Option<Group>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Projection {
    pub distinct: bool,
    pub raw: bool,
    pub terms: Vec<ResultTerm>,
    pub exclude: Vec<Expr>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ResultTerm {
    /// `*` (no expr) or `expr.*` (with expr).
    pub star: bool,
    pub expr: Option<Expr>,
    pub alias: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Binding {
    pub alias: String,
    pub expr: Expr,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WithBinding {
    pub alias: String,
    pub expr: Expr,
    pub recursive: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Group {
    pub terms: Vec<GroupTerm>,
    pub group_as: Option<String>,
    pub letting: Vec<Binding>,
    pub having: Option<Expr>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GroupTerm {
    pub expr: Expr,
    pub alias: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SortTerm {
    pub expr: Expr,
    /// ASC/DESC become string constants; may also be a param/ident expression.
    pub dir: Option<Expr>,
    pub nulls: Option<Expr>,
}

// --- FROM clause ---

#[derive(Debug, Clone, PartialEq)]
pub enum FromTerm {
    Term(SimpleFromTerm),
    Join {
        left: Box<FromTerm>,
        join_type: JoinType,
        op: JoinOp,
        lateral: bool,
        right: SimpleFromTerm,
        on: JoinPredicate,
    },
    Unnest {
        left: Box<FromTerm>,
        join_type: JoinType,
        flatten: bool,
        expr: Expr,
        alias: Option<String>,
    },
    /// `from_terms , [LATERAL] from_term` (the RHS may itself be a join chain,
    /// since JOIN binds tighter than comma).
    CommaJoin {
        left: Box<FromTerm>,
        lateral: bool,
        right: Box<FromTerm>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JoinType {
    Inner,
    LeftOuter,
    RightOuter,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JoinOp {
    Join,
    Nest,
}

#[derive(Debug, Clone, PartialEq)]
pub enum JoinPredicate {
    /// ANSI: `ON <expr>`
    On(Expr),
    /// lookup: `ON [PRIMARY] KEYS <expr>` / `ON [PRIMARY] KEY <expr> [FOR ident]`
    OnKeys {
        primary: bool,
        single: bool,
        validate: bool,
        expr: Expr,
        for_alias: Option<String>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct SimpleFromTerm {
    pub expr: Expr,
    /// Explicit namespace (e.g. `system` in `system:tasks_cache`).
    pub namespace: Option<String>,
    pub alias: Option<String>,
    pub use_clause: Option<UseClause>,
}

/// Simplified `USE` clause; index/hint details are kept loosely for now.
#[derive(Debug, Clone, PartialEq)]
pub struct UseClause {
    pub keys: Option<Expr>,
    pub primary_keys: bool,
    pub validate_keys: bool,
    pub indexes: Vec<IndexRef>,
    pub join_hint: Option<JoinHint>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct IndexRef {
    pub name: Option<String>,
    pub using: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JoinHint {
    Hash,
    NestedLoop,
}
