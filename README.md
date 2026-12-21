[![Title card](title-card.png)](https://github.com/musclehed03)

[github.com/musclehed03](https://github.com/musclehed03) · [dollhousedeviants.com](https://dollhousedeviants.com)

# Designer Core-Engine™

The combined Dollhouse Deviants audio engine: **brain + hands in one
dependency**, for projects that want the whole engine.

- **[Deviant NomosLock™ Engine](https://github.com/musclehed03/Deviant-NomosLock)** —
  the brain. Spectrum, loudness and true-quality measurement (including
  fake-lossless detection), BPM and song clock, musical key, auto-EQ
  curves, DJ mix plans. It thinks, measures, and plans.
- **[Deviant Multimedia Engine™](https://github.com/musclehed03/Deviant-Multimedia-Engine)** —
  the hands. EQ/gain application, crossfade and tempo execution,
  resampling, PipeWire output on Linux (Android backend next). It executes the plan,
  precisely.

The Designer plans; every hand afterward executes her plan.

## This repo is assembly only

No feature development happens here. Each Designer Core-Engine™ release
**pins verified heads of both halves**, wires them together, and ships
under one version number. The combined repo never forks the halves' code —
that is what prevents drift.

- A fix or feature lands in its home repo first; only then does a pin here move.
- Dependency flows one way, forever: this repo depends on both halves;
  the halves never depend on this repo.
- Both halves stay separate and alive. Projects that need only the brain
  take Deviant NomosLock; projects that need only the hands take the Deviant
  Multimedia Engine; projects that need both take this.

The full contract is in
[docs/JOINING-DESIGNER-CORE-ENGINE.md](docs/JOINING-DESIGNER-CORE-ENGINE.md).
How a release is assembled is in [docs/ASSEMBLY.md](docs/ASSEMBLY.md).
Current pins are in [PINS.md](PINS.md).

## The proof loop

The combined product carries its own verification: Deviant NomosLock measures,
the Multimedia Engine acts, Deviant NomosLock measures again and verifies the
action matched intent. If the loop cannot prove the change happened,
the release does not ship.

## Status

**First assembly complete (2026-12-21) — untagged.** Both halves are
pinned at exact verified revisions (see [PINS.md](PINS.md)): Deviant NomosLock
Engine v1.0.0 (frozen, calibration included) and the Deviant Multimedia
Engine at its gate-2 proof-loop head. The proof loop runs green in this
repo: the brain verifies the hands' applied EQ, and rejects the same
claim on a flat control. Crate version 0.1.0. No tag and no release yet
— tagging is a separate decision.

## License

GPL-3.0-only — see [LICENSE](LICENSE). The combination includes the
GPL-3.0 Deviant Multimedia Engine, so the combined product ships under
GPL-3.0 overall. Deviant NomosLock on its own remains MIT OR Apache-2.0 in its
own repo; that is unchanged by this joining.

---

SONJA ON FIRE ★ CODER ★ DEV GIRL · [github.com/musclehed03](https://github.com/musclehed03) · [dollhousedeviants.com](https://dollhousedeviants.com)
