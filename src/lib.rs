//! `lip-core`: reference/interchange crate for the Latent Interconnect
//! Protocol (LIP, "AI Mindmeld") `interp_v1` write rule.
//!
//! # Provenance and honesty labels
//!
//! * **observed**: the `interp_v1` write rule semantics, read directly from
//!   `src/latent_interconnect/writes/rule.py` of PolymathicAI/AI-Mindmeld at
//!   upstream commit `9af4696c730a3600ee16181c71089ede8865954b` (paper:
//!   arXiv 2610.30215), and the typed manifest fields demanded by the
//!   upstream library card template.
//! * **derived**: this crate's bit-exact reproduction of those semantics in
//!   IEEE-754 binary64, matching the SZL reference mirror
//!   (`lip_interp.py`) and its fixture battery (`szl.lip.fixtures/v1`).
//! * **NOT upstream conformance**: this crate has NOT been verified against
//!   upstream tests. NOT affiliated with, endorsed by, or verified by
//!   Polymathic AI.
//!
//! # Positioning
//!
//! This is a reference/interchange crate. It does not load models, does not
//! run connectors, and performs no training. Mesh nodes and governed estate
//! surfaces may use it to validate connector metadata and reproduce write
//! rule arithmetic deterministically.
//!
//! # Doctrine
//!
//! std-only, zero dependencies, `#![forbid(unsafe_code)]`. Floating-point
//! arithmetic is IEEE-754 binary64 with exact (Shewchuk/CPython-`fsum`-style)
//! summation, satisfying the upstream "computed at >= float32" promotion
//! contract. CI enforces the no-dependency and no-unsafe invariants.

#![forbid(unsafe_code)]

pub mod exact_sum;
pub mod interp;
pub mod json;
pub mod manifest;
pub mod sha256;
