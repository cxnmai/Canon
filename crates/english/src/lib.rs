//! Controlled English v0 (ADR 0014): one English sentence to a Canon bool term.
//!
//! Untrusted and outside the kernel: the result is an ordinary term. A sentence
//! with more than one scope reading is an error listing every reading.

mod eval;
mod lexicon;
mod parse;

use canon_kernel::Term;
use canon_logic::Logic;

pub use lexicon::Lexicon;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EnglishError {
    /// A word the lexicon does not know (`pos` is a byte offset into the text).
    Unknown {
        word: String,
        pos: usize,
        hint: String,
    },
    /// More than one scope reading; the surface-order reading comes first.
    Ambiguous { readings: Vec<Term> },
    /// Known words in a shape outside the v0 fragment.
    Unsupported(String),
    /// Lexicon or term construction failed.
    Logic(String),
}

impl std::fmt::Display for EnglishError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EnglishError::Unknown { word, pos, hint } => {
                write!(f, "unknown word `{word}` at byte {pos}: {hint}")
            }
            EnglishError::Ambiguous { readings } => {
                write!(f, "ambiguous sentence: {} readings", readings.len())
            }
            EnglishError::Unsupported(m) => write!(f, "unsupported: {m}"),
            EnglishError::Logic(m) => write!(f, "{m}"),
        }
    }
}

impl std::error::Error for EnglishError {}

pub(crate) fn lg<E: std::fmt::Debug>(e: E) -> EnglishError {
    EnglishError::Logic(format!("{e:?}"))
}

/// Parse one sentence. Exactly one reading gives the term; several give
/// [`EnglishError::Ambiguous`] with every reading (surface order first).
pub fn parse_sentence(l: &Logic, lex: &Lexicon, text: &str) -> Result<Term, EnglishError> {
    let ast = parse::parse(lex, text)?;
    let mut readings = eval::Eval::new(l, lex).readings(&ast)?;
    if readings.len() == 1 {
        Ok(readings.remove(0))
    } else {
        Err(EnglishError::Ambiguous { readings })
    }
}
