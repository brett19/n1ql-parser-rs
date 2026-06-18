//! Lexer adapter: bridges the logos token stream into the triple form
//! (`(start, token, end)`) that lalrpop's external-lexer interface expects, and
//! implements the namespace-disambiguation lookahead from n1ql.go `Lex()`.
//!
//! When a bare identifier (or the `DEFAULT` keyword) names a known namespace and
//! is immediately followed by `:`, it is re-emitted as `Token::NamespaceId`.
//! This distinct token lets the grammar accept `default:bucket` without the
//! `DEFAULT :` / object-member `expr :` LALR conflict. (`system:` is handled in
//! the grammar directly, since `SYSTEM` is not a permitted-identifier.)

use crate::error::LexError;
use crate::token::Token;
use logos::Logos;

pub mod strings;

/// Namespace names that trigger the `NamespaceId` rewrite. Mirrors the Go
/// parser's configured namespaces; "default" is the standard one.
fn is_known_namespace(name: &str) -> bool {
    // strip a leading '#' as n1ql.go does
    let n = name.strip_prefix('#').unwrap_or(name);
    n.eq_ignore_ascii_case("default")
}

pub struct Lexer<'input> {
    inner: logos::SpannedIter<'input, Token>,
    /// One-token lookahead buffer.
    pending: Option<Spanned>,
}

impl<'input> Lexer<'input> {
    pub fn new(input: &'input str) -> Self {
        Lexer {
            inner: Token::lexer(input).spanned(),
            pending: None,
        }
    }

    fn pull(&mut self) -> Option<Spanned> {
        if let Some(p) = self.pending.take() {
            return Some(p);
        }
        self.inner.next().map(|(result, span)| match result {
            Ok(tok) => Ok((span.start, tok, span.end)),
            Err(()) => Err(LexError {
                span,
                message: None,
            }),
        })
    }
}

/// lalrpop external-lexer item: `Ok((start, token, end))` or a `LexError`.
pub type Spanned = Result<(usize, Token, usize), LexError>;

impl<'input> Iterator for Lexer<'input> {
    type Item = Spanned;

    fn next(&mut self) -> Option<Self::Item> {
        let cur = self.pull()?;
        let (start, tok, end) = match cur {
            Ok(t) => t,
            Err(_) => return Some(cur),
        };

        // Candidate namespace name from IDENT or DEFAULT.
        let name = match &tok {
            Token::Ident(s) => Some(s.clone()),
            Token::Default => Some("default".to_string()),
            _ => None,
        };

        if let Some(name) = name {
            if is_known_namespace(&name) {
                // Peek the next token; namespace only if it is a ':'.
                let next = self.pull();
                let is_colon = matches!(&next, Some(Ok((_, Token::Colon, _))));
                self.pending = next;
                if is_colon {
                    return Some(Ok((start, Token::NamespaceId(name), end)));
                }
            }
        }

        // `FROM FIRST|LAST` merge: mirrors n1ql.y's `opt_from_first_last` after
        // `NTH_VALUE(...)`, which yacc accepts via a shift-default on `FROM` to
        // avoid a conflict with the query `FROM` clause. lalrpop has no
        // precedence mechanism, so we collapse the keyword pair into one token
        // here; the window modifier then can't collide with `FROM`.
        //
        // DIVERGENCE FROM THE GO PARSER: this merge is *global*, whereas yacc's
        // shift is *state-local* (only right after `NTH_VALUE(...)`). The Go
        // grammar therefore still accepts `FROM FIRST <expr> FOR <v> IN <arr>
        // END` — a collection-expression literal used as a from-term
        // (`simple_from_term: expr ...`, n1ql.y:1566) — which we would instead
        // mis-tokenize. This construct is exotic and absent from the corpus;
        // strict parity would require tracking `NTH_VALUE(...)` context here.
        if matches!(&tok, Token::From) {
            let next = self.pull();
            match &next {
                Some(Ok((_, Token::First, fl_end))) => {
                    let fl_end = *fl_end;
                    return Some(Ok((start, Token::FromFirst, fl_end)));
                }
                Some(Ok((_, Token::Last, fl_end))) => {
                    let fl_end = *fl_end;
                    return Some(Ok((start, Token::FromLast, fl_end)));
                }
                _ => self.pending = next,
            }
        }

        Some(Ok((start, tok, end)))
    }
}
