# 0044. Keep Swift module imports when moving one item

- **Date:** 2026-12-29
- **Decided by:** Designer-Xiu, on Coord-refactor's and Orc-Xiu's recommendation (#9816, #9820).

## What changed

`SPEC-xiu-surface.md` distinguishes whole-module imports from scoped imports in “Swift imports”. “Move” places
responsibility for checking access to private dependencies on the move planner, before any write.

## Why

`import A` can make many declarations available. The references for one moved item cannot prove that the file
no longer needs A. Replacing the module would break unrelated uses. A scoped import of the moved item, by
contrast, names exactly what must follow it.

Moving a declaration can also put a dependency outside its allowed scope even within the same module. An
import cannot grant access to a private binding, and a successful parse cannot prove that the name still binds.
The planner needs to refuse the move if it cannot establish that access.
