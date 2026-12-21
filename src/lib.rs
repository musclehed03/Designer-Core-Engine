//! Designer Core-Engine — assembly crate.
//!
//! This crate contains **no feature code**. It pins verified heads of the
//! two halves and wires them together under one dependency:
//!
//! - [`brain`] — Deviant NomosLock Engine: analysis, measurement, decisions.
//! - [`hands`] — Deviant Multimedia Engine: EQ/gain application, crossfade
//!   and tempo execution, resampling, output.
//!
//! Feature work belongs in the halves' home repos. The only logic that
//! lives here is assembly wiring and the proof loop
//! (`tests/proof_loop.rs`), the combined product's built-in verification:
//! the brain measures, the hands act, the brain verifies the action
//! matched intent. See `docs/JOINING-DESIGNER-CORE-ENGINE.md`.

/// Deviant NomosLock Engine (the brain), pinned at its v1.0.0 freeze.
pub use nomoslock as brain;

/// Deviant Multimedia Engine (the hands), pinned at its gate-2
/// proof-loop head.
pub use deviant_audio_engine as hands;

/// Exact git revision of the pinned Deviant NomosLock Engine half
/// (tag `v1.0.0` in its home repo).
pub const NOMOSLOCK_REV: &str = "bb8863b9d0eceaea0bff81cd9dd8cbfb2aa04778";

/// Exact git revision of the pinned Deviant Multimedia Engine half.
pub const DEVIANT_MULTIMEDIA_ENGINE_REV: &str = "1aacba3246f3a053a815edbd5ab534c28b2c58ed";
