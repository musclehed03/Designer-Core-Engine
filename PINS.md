# Pins — Designer Core-Engine™

Every assembly pins **exact git revisions** of both halves. No floating
branches, ever. See [docs/ASSEMBLY.md](docs/ASSEMBLY.md) for the rules.

## Current assembly

First assembly cut 2026-12-21, after both gates fell: Deviant NomosLock™ v1
freeze (gate 1, calibration included via DeviantScope's automatic
latency calibration build) and the DME proof loop green against the
frozen brain (gate 2). The combined proof loop passes in this repo
(gate 3): wet run verified, flat control rejected.

| Half | Repo | Pinned revision | Status |
|---|---|---|---|
| Deviant NomosLock Engine (brain) | [musclehed03/Deviant-NomosLock](https://github.com/musclehed03/Deviant-NomosLock) |  `bb8863b9d0eceaea0bff81cd9dd8cbfb2aa04778` | Frozen v1.0.0 (tag `v1.0.0`) + rename commit on top |
| Deviant Multimedia Engine™ (hands) | [musclehed03/Deviant-Multimedia-Engine](https://github.com/musclehed03/Deviant-Multimedia-Engine) | `1aacba3246f3a053a815edbd5ab534c28b2c58ed` | Gate-2 proof-loop head, verified in its home repo |

The same revisions are in `Cargo.toml` and `Cargo.lock`; all three must
agree.

## Pin history

| Date | Designer Core-Engine version | Deviant NomosLock rev | Multimedia Engine rev | Notes |
|---|---|---|---|---|
| 2026-12-21 | 0.1.0 (first assembly, untagged) | `18d30d0` | `1aacba3` | Proof loop green in this repo; no tag/release yet — that is Sonja's separate call |
| 2026-12-21 | 0.1.0 (rename bump, untagged) | `bb8863b` | `1aacba3` | Brain renamed to Deviant NomosLock (trademark knock-out on its original name); pin moved to the rename commit in its home repo; proof loop re-run |
