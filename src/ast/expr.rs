//! Expression AST (Phase 3).
//!
//! Plain syntactic data mirroring how the Go `expression` package constructors
//! are invoked by the grammar — no Formalize, no value system. Faithful to the
//! shapes the yacc actions build (Field/Element/Slice/Between/In/Like/etc.).
//!
//! Coverage so far: literals, identifiers, parameters, path access
//! (field/element/slice/random-element), unary minus, the full binary operator
//! ladder, IS [NOT] NULL/MISSING/VALUED, [NOT] BETWEEN/LIKE/IN/WITHIN, EXISTS,
//! function calls, array/object construction, parentheses.
//!
//! TODO (later phases): CASE, collection expressions (ANY/EVERY/ARRAY/FIRST/
//! OBJECT ... SATISFIES), window functions, subquery expressions, FLATTEN_KEYS.

/// Binary operators, grouped here with the same precedence the yacc table
/// (n1ql.y:384-411) assigns; precedence is enforced by the grammar's rule ladder,
/// not by this enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Or,
    And,
    // comparison (nonassoc)
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    Concat,
    Add,
    Sub,
    Mult,
    Div,
    Mod,
    Pow,
}

/// The `IS [NOT] <x>` predicate targets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IsKind {
    Null,
    Missing,
    Valued,
}

/// Grammar helper: build a binary-operator node.
pub fn bin(op: BinOp, left: Box<Expr>, right: Box<Expr>) -> Box<Expr> {
    Box::new(Expr::Binary { op, left, right })
}

/// The optional aggregate/window tail: (filter, nulls treatment, window).
pub type FuncTail = (
    Option<Box<Expr>>,
    Option<NullsTreatment>,
    Option<Box<WindowSpec>>,
);

/// Grammar helper: build a function-call node from (distinct, star, args) and tail.
pub fn mk_call(name: String, c: (bool, bool, Vec<Expr>), tail: FuncTail) -> Box<Expr> {
    Box::new(Expr::Function {
        name,
        distinct: c.0,
        star: c.1,
        args: c.2,
        filter: tail.0,
        nulls: tail.1,
        over: tail.2,
        from_first_last: None,
    })
}

/// Grammar helper: build the `NTH_VALUE(args) [FROM FIRST|LAST] ...` call node.
/// `FROM FIRST|LAST` (`opt_from_first_last`, n1ql.y:6242) is unique to NTH_VALUE,
/// so it has a dedicated constructor rather than living in the shared `mk_call`.
pub fn mk_nth_value(
    c: (bool, bool, Vec<Expr>),
    ffl: Option<FromFirstLast>,
    tail: FuncTail,
) -> Box<Expr> {
    Box::new(Expr::Function {
        name: "nth_value".to_string(),
        distinct: c.0,
        star: c.1,
        args: c.2,
        filter: tail.0,
        nulls: tail.1,
        over: tail.2,
        from_first_last: ffl,
    })
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    // --- literals ---
    Null,
    Missing,
    Bool(bool),
    Int(i64),
    Num(f64),
    Str(String),

    // --- leaves ---
    /// Plain identifier; `icase` set for `` `x`i `` case-insensitive idents.
    Identifier { name: String, icase: bool },
    /// `$name` / `@name`
    NamedParam(String),
    /// `$1` / `@1`
    PositionalParam(i64),
    /// `?`
    NextParam,

    // --- path / postfix access ---
    /// `expr . name`  (icase for `expr . name`i style and `.[expr]i`)
    Field {
        expr: Box<Expr>,
        name: String,
        icase: bool,
    },
    /// `expr . [ keyexpr ]` and `expr [ keyexpr ]` (dynamic field / element)
    Element {
        expr: Box<Expr>,
        index: Box<Expr>,
        icase: bool,
    },
    /// `expr [ start? : end? ]`
    Slice {
        expr: Box<Expr>,
        start: Option<Box<Expr>>,
        end: Option<Box<Expr>>,
    },
    /// `expr [ ?? ]`
    RandomElement(Box<Expr>),

    // --- operators ---
    /// unary minus
    Neg(Box<Expr>),
    Not(Box<Expr>),
    Binary {
        op: BinOp,
        left: Box<Expr>,
        right: Box<Expr>,
    },

    // --- predicates ---
    Between {
        expr: Box<Expr>,
        low: Box<Expr>,
        high: Box<Expr>,
        negated: bool,
    },
    Like {
        expr: Box<Expr>,
        pattern: Box<Expr>,
        escape: Option<Box<Expr>>,
        negated: bool,
    },
    In {
        expr: Box<Expr>,
        collection: Box<Expr>,
        negated: bool,
    },
    Within {
        expr: Box<Expr>,
        collection: Box<Expr>,
        negated: bool,
    },
    /// `expr IS [NOT] NULL|MISSING|VALUED`
    Is {
        expr: Box<Expr>,
        kind: IsKind,
        negated: bool,
    },
    /// `EXISTS expr`
    Exists(Box<Expr>),

    // --- construction & calls ---
    /// `name ( [DISTINCT|ALL] args )` or `name(*)` (star=true), with optional
    /// aggregate `FILTER (WHERE ...)`, `RESPECT|IGNORE NULLS`, and `OVER (...)`.
    Function {
        name: String,
        distinct: bool,
        star: bool,
        args: Vec<Expr>,
        filter: Option<Box<Expr>>,
        nulls: Option<NullsTreatment>,
        over: Option<Box<WindowSpec>>,
        /// `FROM FIRST|LAST` — only ever set for `NTH_VALUE` (n1ql.y:6242).
        from_first_last: Option<FromFirstLast>,
    },
    Array(Vec<Expr>),
    /// `{ key: value, ... }`. A `None` key is shorthand (`{c1}` ≡ `{"c1": c1}`),
    /// where the engine derives the name from the value expression.
    Object(Vec<ObjectEntry>),

    /// `( <fullselect> )` — a subquery used as an expression.
    Subquery(Box<super::stmt::SelectStmt>),

    /// `SELF`
    SelfExpr,

    /// `NEXT VALUE FOR seq` / `NEXTVAL FOR seq` / `PREV VALUE FOR seq` / `PREVVAL FOR seq`
    SequenceOp {
        next: bool,
        name: Vec<String>,
    },

    /// `( INFER ... )` — a parenthesized INFER used as an expression
    /// (n1ql.y:6010 `LPAREN infer RPAREN` → `NewParenInfer`).
    ParenInfer(Box<super::stmt::Statement>),

    /// `expr . *` — all fields of `expr`. Syntactically only meaningful in a
    /// projection; accepted in the postfix chain to keep the grammar LR(1).
    FieldStar(Box<Expr>),

    /// `CASE [operand] WHEN..THEN.. [ELSE..] END`
    Case {
        operand: Option<Box<Expr>>,
        whens: Vec<(Expr, Expr)>,
        els: Option<Box<Expr>>,
    },

    /// `ANY|SOME|EVERY|ANY AND EVERY <bindings> SATISFIES <cond> END`
    CollPredicate {
        kind: CollKind,
        bindings: Vec<CollBinding>,
        satisfies: Box<Expr>,
    },
    /// `ARRAY|FIRST <value> FOR <bindings> [WHEN <cond>] END`
    CollTransform {
        kind: CollXform,
        value: Box<Expr>,
        bindings: Vec<CollBinding>,
        when: Option<Box<Expr>>,
    },
    /// `OBJECT <name> : <value> FOR <bindings> [WHEN <cond>] END`
    CollObject {
        name: Box<Expr>,
        value: Box<Expr>,
        bindings: Vec<CollBinding>,
        when: Option<Box<Expr>>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NullsTreatment {
    Respect,
    Ignore,
}

/// `FROM FIRST|LAST` modifier on `NTH_VALUE` (n1ql.y:6242 `opt_from_first_last`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FromFirstLast {
    First,
    Last,
}

/// `OVER (...)` window specification, or `OVER name` (name only).
#[derive(Debug, Clone, PartialEq)]
pub struct WindowSpec {
    pub name: Option<String>,
    pub partition: Vec<Expr>,
    pub order_by: Vec<super::stmt::SortTerm>,
    pub frame: Option<WindowFrame>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WindowFrame {
    pub unit: FrameUnit,
    pub extents: Vec<FrameExtent>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameUnit {
    Rows,
    Range,
    Groups,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FrameExtent {
    pub bound: FrameBound,
    pub value: Option<Box<Expr>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameBound {
    UnboundedPreceding,
    UnboundedFollowing,
    CurrentRow,
    ValuePreceding,
    ValueFollowing,
}

/// One `{ ... }` member. `key == None` is shorthand notation.
#[derive(Debug, Clone, PartialEq)]
pub struct ObjectEntry {
    pub key: Option<Expr>,
    pub value: Expr,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CollKind {
    /// ANY / SOME
    Any,
    Every,
    /// ANY AND EVERY / SOME AND EVERY
    AnyEvery,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CollXform {
    Array,
    First,
}

/// A collection binding: `[name :] var IN|WITHIN expr`.
#[derive(Debug, Clone, PartialEq)]
pub struct CollBinding {
    pub name_var: Option<String>,
    pub var: String,
    pub expr: Expr,
    pub within: bool,
}
