//! Corpus-driven parse tests.
//!
//! Instead of running the Go parser as a live oracle (which can't be built
//! without access to Couchbase's private Enterprise modules), we use a committed
//! corpus of statements seeded from the Go query repo's own test suite. Because
//! those statements are exercised by the production engine, their presence
//! establishes them as valid N1QL — so the corpus is our positive oracle.
//!
//!   tests/corpus/positive_harvested.jsonl  ~12.5k statements that MUST parse
//!   tests/corpus/positive_privileges.jsonl curated statements that MUST parse
//!   tests/corpus/negative.jsonl            ungrammatical inputs that MUST be rejected
//!
//!   cargo test -p n1ql-parser --test parse_corpus
//!
//! Set N1QL_CORPUS_ALLOW_FAIL=<n> (or a fraction like 0.02) to tolerate some
//! positive-corpus failures; the test prints the failing statements either way.
//!
//! Every corpus statement falls into exactly one of two categories, each with a
//! distinct contract (see `docs/corpus-exclusions.md`):
//!
//!   1. EXPECTED TO SUCCEED — `positive_harvested.jsonl` + `positive_privileges.jsonl`
//!      (minus `excluded_invalid.jsonl`): MUST parse.
//!   2. EXPECTED TO FAIL — `negative.jsonl` (curated) and `excluded_invalid.jsonl`
//!      (harvested lines that aren't valid N1QL; the Go parser rejects them too):
//!      MUST be rejected.

use std::collections::HashSet;
use std::path::PathBuf;

const EXCLUDED_INVALID: &str = "excluded_invalid.jsonl";

fn crate_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Load a JSONL corpus: one JSON-encoded statement string per line.
fn load(name: &str) -> Vec<String> {
    let path: PathBuf = crate_dir().join("tests/corpus").join(name);
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str::<String>(l).expect("corpus line is a JSON string"))
        .collect()
}

/// Tolerance for positive-corpus failures while the grammar is incomplete.
/// Returns an absolute count derived from N1QL_CORPUS_ALLOW_FAIL (integer count
/// or `0 < f < 1` fraction). Defaults to 0 (strict).
fn allowed_failures(total: usize) -> usize {
    match std::env::var("N1QL_CORPUS_ALLOW_FAIL") {
        Ok(v) if v.contains('.') => {
            let frac: f64 = v.parse().unwrap_or(0.0);
            (frac.clamp(0.0, 1.0) * total as f64).floor() as usize
        }
        Ok(v) => v.parse().unwrap_or(0),
        Err(_) => 0,
    }
}

/// Load one or more corpora into a deduplicated set (for exclusion lookups).
fn load_set(names: &[&str]) -> HashSet<String> {
    let mut set = HashSet::new();
    for n in names {
        set.extend(load(n));
    }
    set
}

fn run_positive_excluding(name: &str, exclude: &[&str]) {
    let excluded = load_set(exclude);
    let stmts: Vec<String> = load(name)
        .into_iter()
        .filter(|s| !excluded.contains(s))
        .collect();
    assert!(!stmts.is_empty(), "{name} should not be empty");

    let mut failures = Vec::new();
    for s in &stmts {
        if let Err(e) = n1ql_parser::parse_statement(s) {
            failures.push(format!("@{}:{} {s}", e.line, e.column));
        }
    }

    let allow = allowed_failures(stmts.len());
    eprintln!(
        "{name}: {} ok / {} total ({} failed, {} allowed)",
        stmts.len() - failures.len(),
        stmts.len(),
        failures.len(),
        allow,
    );
    if failures.len() > allow {
        let limit = std::env::var("N1QL_CORPUS_DUMP").ok().map_or(40, |_| usize::MAX);
        for f in failures.iter().take(limit) {
            eprintln!("  FAILED TO PARSE: {f}");
        }
        panic!(
            "{name}: {} statements failed to parse (allowed {})",
            failures.len(),
            allow
        );
    }
}

#[test]
fn positive_harvested_parse() {
    run_positive_excluding("positive_harvested.jsonl", &[EXCLUDED_INVALID]);
}

/// The excluded-invalid statements are not valid N1QL (verified against
/// `n1ql.y`); confirm our parser rejects every one. This guards against the
/// grammar drifting into accepting them.
#[test]
fn excluded_invalid_rejected() {
    let stmts = load(EXCLUDED_INVALID);
    assert!(!stmts.is_empty(), "{EXCLUDED_INVALID} should not be empty");
    let mut wrongly_accepted = Vec::new();
    for s in &stmts {
        if n1ql_parser::parse_statement(s).is_ok() {
            wrongly_accepted.push(s.clone());
        }
    }
    if !wrongly_accepted.is_empty() {
        for s in &wrongly_accepted {
            eprintln!("  WRONGLY ACCEPTED (should be invalid): {s}");
        }
        panic!(
            "{} statements in {EXCLUDED_INVALID} parsed but should be rejected \
             (reclassify if now genuinely supported)",
            wrongly_accepted.len()
        );
    }
}

#[test]
fn positive_privileges_parse() {
    run_positive_excluding("positive_privileges.jsonl", &[EXCLUDED_INVALID]);
}

#[test]
fn negative_rejected() {
    let stmts = load("negative.jsonl");
    let mut wrongly_accepted = Vec::new();
    for s in &stmts {
        if n1ql_parser::parse_statement(s).is_ok() {
            wrongly_accepted.push(s.clone());
        }
    }
    if !wrongly_accepted.is_empty() {
        for s in &wrongly_accepted {
            eprintln!("  WRONGLY ACCEPTED: {s}");
        }
        panic!(
            "{} ungrammatical statements were accepted",
            wrongly_accepted.len()
        );
    }
}
