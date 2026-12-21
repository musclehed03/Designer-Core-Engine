[![Title card](title-card.png)](https://github.com/musclehed03)

[github.com/musclehed03](https://github.com/musclehed03) · [dollhousedeviants.com](https://dollhousedeviants.com)

# Designer Core-Engine

The combined Dollhouse Deviants audio engine: **brain + hands in one
dependency**, for projects that want the whole engine.

- **[Lumi-Core Engine](https://github.com/musclehed03/Lumi-Core-Engine)** —
  the brain. Spectrum, loudness and true-quality measurement (including
  fake-lossless detection), BPM and song clock, musical key, auto-EQ
  curves, DJ mix plans. It thinks, measures, and plans.
- **[Deviant Multimedia Engine](https://github.com/musclehed03/Deviant-Multimedia-Engine)** —
  the hands. EQ/gain application, crossfade and tempo execution,
  resampling, PipeWire output on Linux and Android. It executes the plan,
  precisely.

The Designer plans; every hand afterward executes her plan.

## This repo is assembly only

No feature development happens here. Each Designer Core-Engine release
**pins verified heads of both halves**, wires them together, and ships
under one version number. The combined repo never forks the halves' code —
that is what prevents drift.

- A fix or feature lands in its home repo first; only then does a pin here move.
- Dependency flows one way, forever: this repo depends on both halves;
  the halves never depend on this repo.
- Both halves stay separate and alive. Projects that need only the brain
  take Lumi-Core; projects that need only the hands take the Deviant
  Multimedia Engine; projects that need both take this.

The full contract is in
[docs/JOINING-DESIGNER-CORE-ENGINE.md](docs/JOINING-DESIGNER-CORE-ENGINE.md).
How a release is assembled is in [docs/ASSEMBLY.md](docs/ASSEMBLY.md).
Current pins are in [PINS.md](PINS.md).

## The proof loop

The combined product carries its own verification: Lumi-Core measures,
the Multimedia Engine acts, Lumi-Core measures again and verifies the
action matched intent. If the loop cannot prove the change happened,
the release does not ship.

## Status

**Pre-assembly (2026-12-21).** This repo is scaffolded and ready; the
first assembly happens when Lumi-Core declares its v1 surface frozen.
The Multimedia Engine side is ready (Build 5 complete). Nothing here is
a release yet, and no version has been tagged.

## License

GPL-3.0-only — see [LICENSE](LICENSE). The combination includes the
GPL-3.0 Deviant Multimedia Engine, so the combined product ships under
GPL-3.0 overall. Lumi-Core on its own remains MIT OR Apache-2.0 in its
own repo; that is unchanged by this joining.

---

SONJA ON FIRE ★ CODER ★ DEV GIRL · [github.com/musclehed03](https://github.com/musclehed03) · [dollhousedeviants.com](https://dollhousedeviants.com)
