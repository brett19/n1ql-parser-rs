//! The N1QL token set, ported from the Go lexer's `n1ql.nex` rules.
use logos::Logos;

#[derive(Logos, Debug, Clone, PartialEq)]
#[logos(skip r"[ \t\r\n\f]+")]
#[logos(skip r"/\*([^*]|\*+[^*/])*\*+/")]
#[logos(skip r"--[^\n\r]*")]
pub enum Token {
    // Symbols & Punctuation
    #[token(".")]
    Dot,

    #[token("+")]
    Plus,

    #[token("-")]
    Minus,

    #[token("*")]
    Star,

    #[token("/")]
    Div,

    #[token("%")]
    Mod,

    #[token("^")]
    Pow,

    #[token("==")]
    DoubleEq,

    #[token("=")]
    Eq,

    #[token("!=")]
    #[token("<>")]
    Ne,

    #[token("<")]
    Lt,

    #[token("<=")]
    Le,

    #[token(">")]
    Gt,

    #[token(">=")]
    Ge,

    #[token("||")]
    Concat,

    #[token("(")]
    LParen,

    #[token(")")]
    RParen,

    #[token("{")]
    LBrace,

    #[token("}")]
    RBrace,

    #[token(",")]
    Comma,

    #[token(":")]
    Colon,

    #[token("[")]
    LBracket,

    #[token("]")]
    RBracket,

    #[token("]i")]
    RBracketIcase,

    #[token(";")]
    Semi,

    #[token("!")]
    NotAToken,

    // Custom tokens
    #[regex(r#"\"(\\\"|\\[^\"]|[^\"\\])*\"?"#, |lex| crate::lexer::strings::process_escape_sequences(lex.slice()).ok())]
    #[regex(r#"\'(\'\'|\\\'|\\[^\']|[^\'\\])*\'?"#, |lex| crate::lexer::strings::process_escape_sequences(lex.slice()).ok())]
    Str(String),

    #[regex(r#"`((\`\`|\\`)|\\[^`]|[^`\\])*`?"#, |lex| crate::lexer::strings::process_escape_sequences(lex.slice()).ok())]
    #[regex(r#"[a-zA-Z_][a-zA-Z0-9_]*"#, |lex| Some(lex.slice().to_string()))]
    Ident(String),

    #[regex(r#"`((\`\`|\\`)|\\[^`]|[^`\\])*`?i"#, |lex| {
        let s = lex.slice();
        let trimmed = &s[0..s.len()-1];
        crate::lexer::strings::process_escape_sequences(trimmed).ok()
    })]
    IdentIcase(String),

    // Synthesized by the lexer adapter (lexer/mod.rs) when a known namespace name
    // (e.g. `default`) is immediately followed by `:`, mirroring n1ql.go's Lex()
    // one-token lookahead. The dummy NUL-delimited pattern only satisfies the
    // logos derive; it can never match real N1QL input.
    #[regex(r#"\x00\x00NS\x00\x00"#, |lex| lex.slice().to_string())]
    NamespaceId(String),

    // Synthesized by the lexer adapter (lexer/mod.rs) when `FROM` is immediately
    // followed by the `FIRST`/`LAST` keyword, mirroring n1ql.y's special-cased
    // `opt_from_first_last` after `NTH_VALUE(...)`. Merging the pair into one
    // token keeps the window `FROM FIRST|LAST` modifier from colliding with the
    // query `FROM` clause (which yacc resolves by shift-default; lalrpop cannot).
    // The dummy NUL-delimited patterns only satisfy the logos derive.
    #[token("\x00\x00FROMFIRST\x00\x00")]
    FromFirst,
    #[token("\x00\x00FROMLAST\x00\x00")]
    FromLast,

    #[regex(r#"[$|@][a-zA-Z_][a-zA-Z0-9_]*"#, |lex| Some(lex.slice()[1..].to_string()))]
    NamedParam(String),

    #[regex(r#"[$|@][1-9][0-9]*"#, |lex| lex.slice()[1..].parse::<i64>().ok())]
    PositionalParam(i64),

    #[regex(r#"/\*\+([^*]|\*+[^*/])*\*+\/"#, |lex| {
        let s = lex.slice();
        Some(s[3..s.len()-2].to_string())
    })]
    #[regex(r#"--\+[^\n\r]*"#, |lex| Some(lex.slice()[3..].to_string()))]
    OptimHints(String),

    #[regex(r"0|[1-9][0-9]*", |lex| {
        let s = lex.slice();
        if let Ok(val) = s.parse::<i64>() {
            if s == val.to_string() {
                return Some(val);
            }
        }
        None
    })]
    Int(i64),

    #[regex(r"(0|[1-9][0-9]*)\.[0-9]+([eE][+-]?[0-9]+)?", |lex| lex.slice().parse::<f64>().ok())]
    #[regex(r"(0|[1-9][0-9]*)[eE][+-]?[0-9]+", |lex| lex.slice().parse::<f64>().ok())]
    Num(f64),

    #[token("??")]
    RandomElement,

    #[token("?")]
    NextParam,

    // Case-insensitive Keywords
    #[regex("(?i)[aa][dd][vv][ii][ss][ee]")]
    Advise,

    #[regex("(?i)[aa][ll][ll]")]
    All,

    #[regex("(?i)[aa][ll][tt][ee][rr]")]
    Alter,

    #[regex("(?i)[aa][nn][aa][ll][yy][zz][ee]")]
    Analyze,

    #[regex("(?i)[aa][nn][dd]")]
    And,

    #[regex("(?i)[aa][nn][yy]")]
    Any,

    #[regex("(?i)[aa][rr][rr][aa][yy]")]
    Array,

    #[regex("(?i)[aa][ss]")]
    As,

    #[regex("(?i)[aa][ss][cc]")]
    Asc,

    #[regex("(?i)[aa][tt]")]
    At,

    #[regex("(?i)[bb][ee][gg][ii][nn]")]
    Begin,

    #[regex("(?i)[bb][ee][tt][ww][ee][ee][nn]")]
    Between,

    #[regex("(?i)[bb][ii][nn][aa][rr][yy]")]
    Binary,

    #[regex("(?i)[bb][oo][oo][ll][ee][aa][nn]")]
    Boolean,

    #[regex("(?i)[bb][rr][ee][aa][kk]")]
    Break,

    #[regex("(?i)[bb][uu][cc][kk][ee][tt]")]
    Bucket,

    #[regex("(?i)[bb][uu][ii][ll][dd]")]
    Build,

    #[regex("(?i)[bb][yy]")]
    By,

    #[regex("(?i)[cc][aa][cc][hh][ee]")]
    Cache,

    #[regex("(?i)[cc][aa][ll][ll]")]
    Call,

    #[regex("(?i)[cc][aa][ss][ee]")]
    Case,

    #[regex("(?i)[cc][aa][ss][tt]")]
    Cast,

    #[regex("(?i)[cc][aa][tt][aa][ll][oo][gg]")]
    Catalog,

    #[regex("(?i)[cc][ll][uu][ss][tt][ee][rr]")]
    Cluster,

    #[regex("(?i)[cc][oo][ll][ll][aa][tt][ee]")]
    Collate,

    #[regex("(?i)[cc][oo][ll][ll][ee][cc][tt][ii][oo][nn]")]
    Collection,

    #[regex("(?i)[cc][oo][mm][mm][ii][tt]")]
    Commit,

    #[regex("(?i)[cc][oo][mm][mm][ii][tt][tt][ee][dd]")]
    Committed,

    #[regex("(?i)[cc][oo][nn][nn][ee][cc][tt]")]
    Connect,

    #[regex("(?i)[cc][oo][nn][ss][uu][mm][ee]")]
    Consume,

    #[regex("(?i)[cc][oo][nn][tt][ii][nn][uu][ee]")]
    Continue,

    #[regex("(?i)[cc][rr][ee][aa][tt][ee]")]
    Create,

    #[regex("(?i)[cc][rr][ee][dd][ee][nn][tt][ii][aa][ll][ss][tt][oo][rr][ee]")]
    Credentialstore,

    #[regex("(?i)[cc][uu][rr][rr][ee][nn][tt]")]
    Current,

    #[regex("(?i)[cc][yy][cc][ll][ee]")]
    Cycle,

    #[regex("(?i)[dd][aa][tt][aa][bb][aa][ss][ee]")]
    Database,

    #[regex("(?i)[dd][aa][tt][aa][ss][ee][tt]")]
    Dataset,

    #[regex("(?i)[dd][aa][tt][aa][ss][tt][oo][rr][ee]")]
    Datastore,

    #[regex("(?i)[dd][ee][cc][ll][aa][rr][ee]")]
    Declare,

    #[regex("(?i)[dd][ee][cc][rr][ee][mm][ee][nn][tt]")]
    Decrement,

    #[regex("(?i)[dd][ee][ff][aa][uu][ll][tt]")]
    Default,

    #[regex("(?i)[dd][ee][ll][ee][tt][ee]")]
    Delete,

    #[regex("(?i)[dd][ee][nn][ss][ee]")]
    Dense,

    #[regex("(?i)[dd][ee][rr][ii][vv][ee][dd]")]
    Derived,

    #[regex("(?i)[dd][ee][ss][cc]")]
    Desc,

    #[regex("(?i)[dd][ee][ss][cc][rr][ii][bb][ee]")]
    Describe,

    #[regex("(?i)[dd][ii][ss][tt][ii][nn][cc][tt]")]
    Distinct,

    #[regex("(?i)[dd][oo]")]
    Do,

    #[regex("(?i)[dd][rr][oo][pp]")]
    Drop,

    #[regex("(?i)[ee][aa][cc][hh]")]
    Each,

    #[regex("(?i)[ee][ll][ee][mm][ee][nn][tt]")]
    Element,

    #[regex("(?i)[ee][ll][ss][ee]")]
    Else,

    #[regex("(?i)[ee][nn][dd]")]
    End,

    #[regex("(?i)[ee][ss][cc][aa][pp][ee]")]
    Escape,

    #[regex("(?i)[ee][vv][ee][rr][yy]")]
    Every,

    #[regex("(?i)[ee][xx][cc][ee][pp][tt]")]
    Except,

    #[regex("(?i)[ee][xx][cc][ll][uu][dd][ee]")]
    Exclude,

    #[regex("(?i)[ee][xx][ee][cc][uu][tt][ee]")]
    Execute,

    #[regex("(?i)[ee][xx][ii][ss][tt][ss]")]
    Exists,

    #[regex("(?i)[ee][xx][pp][ll][aa][ii][nn]")]
    Explain,

    #[regex("(?i)[ee][xx][tt][ee][rr][nn][aa][ll]")]
    External,

    #[regex("(?i)[ff][aa][ll][ss][ee]")]
    False,

    #[regex("(?i)[ff][ee][tt][cc][hh]")]
    Fetch,

    #[regex("(?i)[ff][ii][ll][tt][ee][rr]")]
    Filter,

    #[regex("(?i)[ff][ii][rr][ss][tt]")]
    First,

    #[regex("(?i)[ff][ll][aa][tt][tt][ee][nn]")]
    Flatten,

    #[regex("(?i)[ff][ll][aa][tt][tt][ee][nn][_][kk][ee][yy][ss]")]
    FlattenKeys,

    #[regex("(?i)[ff][ll][uu][ss][hh]")]
    Flush,

    #[regex("(?i)[ff][oo][ll][ll][oo][ww][ii][nn][gg]")]
    Following,

    #[regex("(?i)[ff][oo][rr]")]
    For,

    #[regex("(?i)[ff][oo][rr][cc][ee]")]
    Force,

    #[regex("(?i)[ff][rr][oo][mm]")]
    From,

    #[regex("(?i)[ff][tt][ss]")]
    Fts,

    #[regex("(?i)[ff][uu][nn][cc][tt][ii][oo][nn]")]
    Function,

    #[regex("(?i)[gg][oo][ll][aa][nn][gg]")]
    Golang,

    #[regex("(?i)[gg][rr][aa][nn][tt]")]
    Grant,

    #[regex("(?i)[gg][rr][oo][uu][pp]")]
    Group,

    #[regex("(?i)[gg][rr][oo][uu][pp][ss]")]
    Groups,

    #[regex("(?i)[gg][ss][ii]")]
    Gsi,

    #[regex("(?i)[hh][aa][ss][hh]")]
    Hash,

    #[regex("(?i)[hh][aa][vv][ii][nn][gg]")]
    Having,

    #[regex("(?i)[ii][ff]")]
    If,

    #[regex("(?i)[ii][gg][nn][oo][rr][ee]")]
    Ignore,

    #[regex("(?i)[ii][ll][ii][kk][ee]")]
    Ilike,

    #[regex("(?i)[ii][nn]")]
    In,

    #[regex("(?i)[ii][nn][cc][ll][uu][dd][ee]")]
    Include,

    #[regex("(?i)[ii][nn][cc][rr][ee][mm][ee][nn][tt]")]
    Increment,

    #[regex("(?i)[ii][nn][dd][ee][xx]")]
    Index,

    #[regex("(?i)[ii][nn][ff][ee][rr]")]
    Infer,

    #[regex("(?i)[ii][nn][ll][ii][nn][ee]")]
    Inline,

    #[regex("(?i)[ii][nn][nn][ee][rr]")]
    Inner,

    #[regex("(?i)[ii][nn][ss][ee][rr][tt]")]
    Insert,

    #[regex("(?i)[ii][nn][tt][ee][rr][ss][ee][cc][tt]")]
    Intersect,

    #[regex("(?i)[ii][nn][tt][oo]")]
    Into,

    #[regex("(?i)[ii][ss]")]
    Is,

    #[regex("(?i)[ii][ss][oo][ll][aa][tt][ii][oo][nn]")]
    Isolation,

    #[regex("(?i)[jj][aa][vv][aa][ss][cc][rr][ii][pp][tt]")]
    Javascript,

    #[regex("(?i)[jj][oo][ii][nn]")]
    Join,

    #[regex("(?i)[kk][ee][yy]")]
    Key,

    #[regex("(?i)[kk][ee][yy][ss]")]
    Keys,

    #[regex("(?i)[kk][ee][yy][ss][pp][aa][cc][ee]")]
    Keyspace,

    #[regex("(?i)[kk][nn][oo][ww][nn]")]
    Known,

    #[regex("(?i)[ll][aa][nn][gg][uu][aa][gg][ee]")]
    Language,

    #[regex("(?i)[ll][aa][ss][tt]")]
    Last,

    #[regex("(?i)[ll][aa][tt][ee][rr][aa][ll]")]
    Lateral,

    #[regex("(?i)[ll][ee][ff][tt]")]
    Left,

    #[regex("(?i)[ll][ee][tt]")]
    Let,

    #[regex("(?i)[ll][ee][tt][tt][ii][nn][gg]")]
    Letting,

    #[regex("(?i)[ll][ee][vv][ee][ll]")]
    Level,

    #[regex("(?i)[ll][ii][kk][ee]")]
    Like,

    #[regex("(?i)[ll][ii][mm][ii][tt]")]
    Limit,

    #[regex("(?i)[ll][ss][mm]")]
    Lsm,

    #[regex("(?i)[mm][aa][pp]")]
    Map,

    #[regex("(?i)[mm][aa][pp][pp][ii][nn][gg]")]
    Mapping,

    #[regex("(?i)[mm][aa][tt][cc][hh][ee][dd]")]
    Matched,

    #[regex("(?i)[mm][aa][tt][ee][rr][ii][aa][ll][ii][zz][ee][dd]")]
    Materialized,

    #[regex("(?i)[mm][aa][xx][vv][aa][ll][uu][ee]")]
    Maxvalue,

    #[regex("(?i)[mm][ee][rr][gg][ee]")]
    Merge,

    #[regex("(?i)[mm][ii][nn][vv][aa][ll][uu][ee]")]
    Minvalue,

    #[regex("(?i)[mm][ii][ss][ss][ii][nn][gg]")]
    Missing,

    #[regex("(?i)[mm][uu][ll][tt][ii]")]
    Multi,

    #[regex("(?i)[nn][aa][mm][ee][ss][pp][aa][cc][ee]")]
    Namespace,

    #[regex("(?i)[nn][ee][ss][tt]")]
    Nest,

    #[regex("(?i)[nn][ee][xx][tt]")]
    Next,

    #[regex("(?i)[nn][ee][xx][tt][vv][aa][ll]")]
    Nextval,

    #[regex("(?i)[nn][ll]")]
    Nl,

    #[regex("(?i)[nn][oo]")]
    No,

    #[regex("(?i)[nn][oo][tt]")]
    Not,

    #[regex("(?i)[nn][tt][hh][_][vv][aa][ll][uu][ee]")]
    NthValue,

    #[regex("(?i)[nn][uu][ll][ll]")]
    Null,

    #[regex("(?i)[nn][uu][ll][ll][ss]")]
    Nulls,

    #[regex("(?i)[nn][un][mm][bb][ee][rr]")]
    Number,

    #[regex("(?i)[oo][bb][jj][ee][cc][tt]")]
    Object,

    #[regex("(?i)[oo][ff][ff][ss][ee][tt]")]
    Offset,

    #[regex("(?i)[oo][nn]")]
    On,

    #[regex("(?i)[oo][pp][tt][ii][oo][nn]")]
    Option,

    #[regex("(?i)[oo][pp][tt][ii][oo][nn][ss]")]
    Options,

    #[regex("(?i)[oo][rr]")]
    Or,

    #[regex("(?i)[oo][rr][dd][ee][rr]")]
    Order,

    #[regex("(?i)[oo][tt][hh][ee][rr][ss]")]
    Others,

    #[regex("(?i)[oo][uu][tt][ee][rr]")]
    Outer,

    #[regex("(?i)[oo][vv][ee][rr]")]
    Over,

    #[regex("(?i)[pp][aa][rr][ss][ee]")]
    Parse,

    #[regex("(?i)[pp][aa][rr][tt][ii][tt][ii][oo][nn]")]
    Partition,

    #[regex("(?i)[pp][aa][ss][ss][ww][oo][rr][dd]")]
    Password,

    #[regex("(?i)[pp][aa][tt][hh]")]
    Path,

    #[regex("(?i)[pp][oo][oo][ll]")]
    Pool,

    #[regex("(?i)[pp][rr][ee][cc][ee][dd][ii][nn][gg]")]
    Preceding,

    #[regex("(?i)[pp][rr][ee][pp][aa][rr][ee]")]
    Prepare,

    #[regex("(?i)[pp][rr][ee][vv]")]
    Prev,

    #[regex("(?i)[pp][rr][ee][vv][vv][aa][ll]")]
    Prevval,

    #[regex("(?i)[pp][rr][ii][mm][aa][rr][yy]")]
    Primary,

    #[regex("(?i)[pp][rr][ii][vv][aa][tt][ee]")]
    Private,

    #[regex("(?i)[pp][rr][ii][vv][ii][ll][ee][gg][ee]")]
    Privilege,

    #[regex("(?i)[pp][rr][oo][bb][ee]")]
    Probe,

    #[regex("(?i)[pp][rr][oo][cc][ee][dd][uu][rr][ee]")]
    Procedure,

    #[regex("(?i)[pp][uu][bb][ll][ii][cc]")]
    Public,

    #[regex("(?i)[rr][aa][nn][gg][ee]")]
    Range,

    #[regex("(?i)[rr][aa][ww]")]
    Raw,

    #[regex("(?i)[rr][ee][aa][dd]")]
    Read,

    #[regex("(?i)[rr][ee][aa][ll][mm]")]
    Realm,

    #[regex("(?i)[rr][ee][cc][uu][rr][ss][ii][vv][ee]")]
    Recursive,

    #[regex("(?i)[rr][ee][dd][uu][cc][ee]")]
    Reduce,

    #[regex("(?i)[rr][ee][nn][aa][mm][ee]")]
    Rename,

    #[regex("(?i)[rr][ee][pp][ll][aa][cc][ee]")]
    Replace,

    #[regex("(?i)[rr][ee][ss][pp][ee][cc][tt]")]
    Respect,

    #[regex("(?i)[rr][ee][ss][tt][aa][rr][tt]")]
    Restart,

    #[regex("(?i)[rr][ee][ss][tt][rr][ii][cc][tt]")]
    Restrict,

    #[regex("(?i)[rr][ee][tt][uu][rr][nn]")]
    Return,

    #[regex("(?i)[rr][ee][tt][uu][rr][nn][ii][nn][gg]")]
    Returning,

    #[regex("(?i)[rr][ee][vv][oo][kk][ee]")]
    Revoke,

    #[regex("(?i)[rr][ii][gg][hh][tt]")]
    Right,

    #[regex("(?i)[rr][oo][ll][ee]")]
    Role,

    #[regex("(?i)[rr][oo][ll][ee][ss]")]
    Roles,

    #[regex("(?i)[rr][oo][ll][ll][bb][aa][cc][kk]")]
    Rollback,

    #[regex("(?i)[rr][oo][ww]")]
    Row,

    #[regex("(?i)[rr][oo][ww][ss]")]
    Rows,

    #[regex("(?i)[ss][aa][tt][ii][ss][ff][ii][ee][ss]")]
    Satisfies,

    #[regex("(?i)[ss][aa][vv][ee]")]
    Save,

    #[regex("(?i)[ss][aa][vv][ee][pp][oo][ii][nn][tt]")]
    Savepoint,

    #[regex("(?i)[ss][cc][hh][ee][mm][aa]")]
    Schema,

    #[regex("(?i)[ss][cc][oo][pp][ee]")]
    Scope,

    #[regex("(?i)[ss][ee][ll][ee][cc][tt]")]
    Select,

    #[regex("(?i)[ss][ee][ll][ff]")]
    Self_,

    #[regex("(?i)[ss][ee][qq][uu][ee][nn][cc][ee]")]
    Sequence,

    #[regex("(?i)[ss][ee][tt]")]
    Set,

    #[regex("(?i)[ss][hh][oo][ww]")]
    Show,

    #[regex("(?i)[ss][nn][aa][pp][ss][hh][oo][tt]")]
    Snapshot,

    #[regex("(?i)[ss][oo][mm][ee]")]
    Some,

    #[regex("(?i)[ss][oo][uu][rr][cc][ee]")]
    Source,

    #[regex("(?i)[ss][pp][aa][rr][ss][ee]")]
    Sparse,

    #[regex("(?i)[ss][tt][aa][rr][tt]")]
    Start,

    #[regex("(?i)[ss][tt][aa][tt][ii][ss][tt][ii][cc][ss]")]
    Statistics,

    #[regex("(?i)[ss][tt][rr][ii][nn][gg]")]
    String,

    #[regex("(?i)[ss][yy][ss][tt][ee][mm]")]
    System,

    #[regex("(?i)[tt][hh][ee][nn]")]
    Then,

    #[regex("(?i)[tt][ii][ee][ss]")]
    Ties,

    #[regex("(?i)[tt][ii][mm][ee][ss][tt][aa][mm][pp]")]
    Timestamp,

    #[regex("(?i)[tt][oo]")]
    To,

    #[regex("(?i)[tt][rr][aa][nn]")]
    Tran,

    #[regex("(?i)[tt][rr][aa][nn][ss][aa][cc][tt][ii][oo][nn]")]
    Transaction,

    #[regex("(?i)[tt][rr][ii][gg][gg][ee][rr]")]
    Trigger,

    #[regex("(?i)[tt][rr][uu][ee]")]
    True,

    #[regex("(?i)[tt][rr][uu][nn][cc][aa][tt][ee]")]
    Truncate,

    #[regex("(?i)[tt][yy][pp][ee]")]
    Type,

    #[regex("(?i)[uu][nn][bb][oo][uu][nn][dd][ee][dd]")]
    Unbounded,

    #[regex("(?i)[uu][nn][dd][ee][rr]")]
    Under,

    #[regex("(?i)[uu][nn][ii][oo][nn]")]
    Union,

    #[regex("(?i)[uu][nn][ii][qq][uu][ee]")]
    Unique,

    #[regex("(?i)[uu][nn][kk][nn][oo][ww][nn]")]
    Unknown,

    #[regex("(?i)[uu][nn][nn][ee][ss][tt]")]
    Unnest,

    #[regex("(?i)[uu][nn][ss][ee][tt]")]
    Unset,

    #[regex("(?i)[uu][pp][dd][aa][tt][ee]")]
    Update,

    #[regex("(?i)[uu][pp][ss][ee][rr][tt]")]
    Upsert,

    #[regex("(?i)[uu][ss][ee]")]
    Use,

    #[regex("(?i)[uu][ss][ee][rr]")]
    User,

    #[regex("(?i)[uu][ss][ee][rr][ss]")]
    Users,

    #[regex("(?i)[uu][ss][ii][nn][gg]")]
    Using,

    #[regex("(?i)[vv][aa][ll][ii][dd][aa][tt][ee]")]
    Validate,

    #[regex("(?i)[vv][aa][ll][uu][ee]")]
    Value,

    #[regex("(?i)[vv][aa][ll][uu][ee][dd]")]
    Valued,

    #[regex("(?i)[vv][aa][ll][uu][ee][ss]")]
    Values,

    #[regex("(?i)[vv][ee][cc][tt][oo][rr]")]
    Vector,

    #[regex("(?i)[vv][ii][aa]")]
    Via,

    #[regex("(?i)[vv][ii][ee][ww]")]
    View,

    #[regex("(?i)[ww][hh][ee][nn]")]
    When,

    #[regex("(?i)[ww][hh][ee][rr][ee]")]
    Where,

    #[regex("(?i)[ww][hh][ii][ll][ee]")]
    While,

    #[regex("(?i)[ww][ii][nn][dd][oo][ww]")]
    Window,

    #[regex("(?i)[ww][ii][tt][hh]")]
    With,

    #[regex("(?i)[ww][ii][tt][hh][ii][nn]")]
    Within,

    #[regex("(?i)[ww][oo][rr][kk]")]
    Work,

    #[regex("(?i)[xx][oo][rr]")]
    Xor,

    #[regex("(?i)[cc][oo][rr][rr][ee][ll][aa][tt][ee][dd]")]
    Correlated,

    #[regex("(?i)[cc][oo][vv][ee][rr]")]
    Cover,

    #[regex("(?i)[0-9][0-9]*[a-za-z_][0-9a-za-z_]*")]
    Error,

    #[regex("(?i)[_][ii][nn][dd][ee][xx][_][cc][oo][nn][dd][ii][tt][ii][oo][nn]")]
    IndexCondition,

    #[regex("(?i)[_][ii][nn][dd][ee][xx][_][kk][ee][yy]")]
    IndexKey,

}