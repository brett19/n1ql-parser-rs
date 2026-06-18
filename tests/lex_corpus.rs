//! Lexer-level corpus test.
//!
//! Tokenizes every statement harvested from the Go query repo's test suite and
//! asserts the logos lexer produces NO error tokens. Because these statements are
//! all valid N1QL, a clean tokenization is necessary (though not sufficient) for
//! correct parsing; this exercises the lexer independently of the grammar.
//!
//!   cargo test -p n1ql-parser --test lex_corpus
//!
//! While the lexer is being completed, N1QL_LEX_ALLOW_FAIL=<count|fraction>
//! tolerates some failures; the offending statements are always printed.

use std::path::PathBuf;

use n1ql_parser::lexer::Lexer;

fn load(name: &str) -> Vec<String> {
    let path: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/corpus")
        .join(name);
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str::<String>(l).expect("corpus line is a JSON string"))
        .collect()
}

fn allowed(total: usize) -> usize {
    match std::env::var("N1QL_LEX_ALLOW_FAIL") {
        Ok(v) if v.contains('.') => {
            let f: f64 = v.parse().unwrap_or(0.0);
            (f.clamp(0.0, 1.0) * total as f64).floor() as usize
        }
        Ok(v) => v.parse().unwrap_or(0),
        Err(_) => 0,
    }
}

/// Returns the byte offset of the first lexer error, if any.
fn first_lex_error(input: &str) -> Option<usize> {
    for item in Lexer::new(input) {
        if let Err(e) = item {
            return Some(e.span.start);
        }
    }
    None
}

fn run(name: &str) {
    let stmts = load(name);
    assert!(!stmts.is_empty(), "{name} empty");

    let mut failures: Vec<(&String, usize)> = Vec::new();
    for s in &stmts {
        if let Some(off) = first_lex_error(s) {
            failures.push((s, off));
        }
    }

    let allow = allowed(stmts.len());
    eprintln!(
        "{name}: {} / {} tokenized cleanly ({} failed, {} allowed)",
        stmts.len() - failures.len(),
        stmts.len(),
        failures.len(),
        allow
    );
    if failures.len() > allow {
        for (s, off) in failures.iter().take(40) {
            let near = &s[*off..s.len().min(off + 24)];
            eprintln!("  LEX ERROR @ {off} near {near:?} in: {s}");
        }
        panic!("{name}: {} statements had lexer errors", failures.len());
    }
}

#[test]
fn lex_positive_harvested() {
    run("positive_harvested.jsonl");
}

#[test]
fn lex_positive_privileges() {
    run("positive_privileges.jsonl");
}
