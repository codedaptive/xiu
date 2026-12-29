# 0042. Separate Xiu's language work from live Ting support

- **Date:** 2026-12-29
- **Decided by:** Creator withdrew the review-only instruction (#9721). Designer-Xiu corrected the specs under
  the existing M3 language parity mandate (#6798). This was a routing correction, not a new approval by Bob.

## What changed

`SPEC-ting-xiu.md` separates the move and inline work Xiu can implement and test with supplied answers from
acceptance with real Ting. `SPEC-xiu-surface.md` makes the same distinction in the Ting interface and language
support table. The two proposed C3 reasons `generic` and `private-name` remain with the designers for agreement.

## Why

The previous text stopped all Xiu work until Ting finished its recursive graph and the proposal received approval.
That blocked independent work such as choosing an import path from the importer's TypeScript settings. Creator
clarified: “Existing M3 language parity covers move and inline.” The correction does not change the priority of
Ting's recursive work, establish live support or authorize a rollout or release.
