# Assembly — how a Designer Core-Engine™ release is built

This repo contains no feature development. An assembly is a release
engineering act, not a coding act. If a step below needs new code in
either half, stop: that code belongs in its home repo, gets verified
there, and only then does the pin here move.

## Assembly gate — all three must hold before the first assembly

1. **Deviant NomosLock™ v1 freeze.** Deviant NomosLock declares its v1 surface frozen
   (accuracy sequence complete, freeze tag cut in the Deviant NomosLock repo).
2. **Proof loop green.** The Deviant Multimedia Engine™'s proof loop
   runs green against the frozen brain.
3. **End-to-end verify test passes.** Brain plans → hands execute →
   brain measures the result and verifies the quality change actually
   happened (`verify_eq_upgrade` PASS, with the flat/negative control
   REJECTED). If the loop cannot prove itself, it does not ship.

## Pin discipline

- Every pin is an **exact git revision**, never a floating branch.
- Pins live in [../PINS.md](../PINS.md) and, once a workspace exists,
  in the workspace manifest at the same revisions. The two must agree.
- Moving a pin requires: the new head is verified in its home repo
  (gates green there), the proof loop re-runs green here, and PINS.md
  is updated in the same commit as the pin change.

## Release checklist

1. Confirm both halves' pinned heads are verified in their home repos.
2. Update pins (exact revisions) + PINS.md in one commit.
3. Run the proof loop and the end-to-end verify test; record results.
4. Confirm no code in this repo duplicates code from either half
   (assembly wiring and integration tests only).
5. Release notes, in this order: **Added features first, then Fixed** —
   drawn from the halves' changes since the previous pins.
6. Tagging and releasing happen only on Sonja's explicit say-so.

## What lives here

- Assembly wiring between the two pinned halves
- The proof-loop harness (the product's built-in verification)
- Integration tests for the combined surface
- Release notes and pin records

## What never lives here

- Feature code for the brain (home: Deviant NomosLock Engine)
- Feature code for the hands (home: Deviant Multimedia Engine)
- A third copy of anything from either half
