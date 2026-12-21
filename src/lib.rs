//! Designer Core-Engine — assembly crate.
//!
//! This crate contains **no feature code**. It pins verified heads of the
//! two halves and wires them together under one dependency:
//!
//! - [`brain`] — Lumi-Core Engine: analysis, measurement, decisions.
//! - [`hands`] — Deviant Multimedia Engine: EQ/gain application, crossfade
//!   and tempo execution, resampling, output.
//!
//! Feature work belongs in the halves' home repos. The only logic that
//! lives here is assembly wiring and the proof loop
//! (`tests/proof_loop.rs`), the combined product's built-in verification:
//! the brain measures, the hands act, the brain verifies the action
//! matched intent. See `docs/JOINING-DESIGNER-CORE-ENGINE.md`.

/// Lumi-Core Engine (the brain), pinned at its v1.0.0 freeze.
pub use lumi_core as brain;

/// Deviant Multimedia Engine (the hands), pinned at its gate-2
/// proof-loop head.
pub use deviant_audio_engine as hands;

/// Exact git revision of the pinned Lumi-Core Engine half
/// (tag `v1.0.0` in its home repo).
pub const LUMI_CORE_REV: &str = "18d30d02eb6bf93d243086ce396b1029d1cb6763";

/// Exact git revision of the pinned Deviant Multimedia Engine half.
pub const DEVIANT_MULTIMEDIA_ENGINE_REV: &str = "1aacba3246f3a053a815edbd5ab534c28b2c58ed";
