# n1ql-parser

A faithful Rust port of Couchbase's Go `parser/n1ql` package, built on
[logos](https://crates.io/crates/logos) (lexer) +
[lalrpop](https://crates.io/crates/lalrpop) (parser).

## Scope

- **Behavioral parity with the Go parser** — the same inputs parse, the same
  inputs are rejected, and accepted inputs yield an equivalent syntax tree.
- **Error parity:** we match *which* inputs error and the reported **line/column**;
  exact message text is best-effort.
- **Out of scope:** "formalize" (semantic identifier resolution / correlation
  analysis). The AST is shaped so a formalizer can be added later, but the parser
  performs no semantic resolution.

See the workspace [`docs/`](../docs) folder for the
[testing approach](../docs/testing-approach.md),
[corpus exclusions](../docs/corpus-exclusions.md), and
[behavioral differences & known bugs](../docs/behavioral-differences.md).

This work is based on 881278ea of the query repository.

## Usage

```rust
use n1ql_parser::{parse_statement, parse_expression};

let stmt = parse_statement("SELECT name FROM users WHERE age > 21")?;
let expr = parse_expression("a + b * c")?;
```

`parse_statement` covers the full N1QL/SQL++ statement grammar: SELECT/fullselect
(with WITH/CTE, ANSI + lookup joins, NEST/UNNEST, set operations, subqueries), the
DML statements (INSERT/UPSERT/UPDATE/DELETE/MERGE), DDL (indexes, scopes,
collections, functions, sequences, groups, users, buckets), access control
(GRANT/REVOKE), transactions, and the EXPLAIN/ADVISE/PREPARE/EXECUTE wrappers.
`parse_expression` parses a standalone expression (operators, literals, paths,
function calls, collection expressions, and construction). Both return a position
-bearing `ParseError` on failure.

## Layout

```
src/
  lib.rs            public API: parse_statement / parse_expression
  token.rs          the full token set (ported from n1ql.nex)
  lexer/mod.rs      logos -> lalrpop adapter (spans, namespace + FROM FIRST/LAST disambiguation)
  lexer/strings.rs  ProcessEscapeSequences port from util.go
  ast/             expression and statement nodes
  parser/grammar.lalrpop   the N1QL grammar
  error.rs          ParseError with line/column
tests/
  corpus/           committed positive + curated negative corpora
  lex_corpus.rs     lexer-only gate
  parse_corpus.rs   corpus-driven parse test
```

## Testing

The parser is validated against a committed corpus of statements that were
originally harvested from the Go query repo's own test suite (rather than a live
Go oracle — building the Go parser here is impractical, as it transitively pulls
in Couchbase private Enterprise modules). Those statements are exercised by the
production engine, so their presence establishes them as valid N1QL. The corpus
files live in `tests/corpus/` and are checked in, so the test suite is
self-contained. Full rationale: [docs/testing-approach.md](../docs/testing-approach.md).

```sh
# run the unit + corpus tests:
cargo test -p n1ql-parser

# tolerate some positive-corpus failures (count or fraction):
N1QL_CORPUS_ALLOW_FAIL=0.02 cargo test -p n1ql-parser
```

The corpus currently passes 100% strict: ~12.5k statements plus the curated
privileges statements all parse, and the negative/invalid corpora are all
rejected.
