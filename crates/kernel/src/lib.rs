//! Trusted proof kernel of Canon (`docs/kernel/spec.md` is normative).
//!
//! This crate is the whole trusted computing base. Only this crate can
//! construct a `Thm`, and it does so only through primitive inference rules.
//! Everything outside it (parser, elaborator, tactics, model finders) is
//! untrusted. See `docs/decisions/0002-lcf-kernel-in-rust.md`.
//!
//! Rules for changing this crate:
//! - no `unsafe` (forbidden at the workspace level);
//! - no dependencies;
//! - stay within the line budget enforced by `scripts/kernel-budget.sh`;
//! - every change ships adversarial tests (in `crates/kernel/tests/`) that
//!   must fail when a rule's side condition is violated.
//!
//! The kernel logic is chosen by milestone M1; see `docs/ROADMAP.md`.
