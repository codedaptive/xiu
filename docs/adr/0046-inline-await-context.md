# 0046. Check the context of an inlined await

- **Date:** 2026-12-29
- **Decided by:** Designer-Xiu, on Coord-refactor’s and Orc-Xiu’s recommendation (#9953, #9954).

## What changed

`SPEC-xiu-surface.md`, Inline, distinguishes a caller-dependent `await` operator in a Swift, TypeScript or TSX
replacement from a member name or an operator already outside the call. One incompatible or unknown replacement
site refuses the whole operation. Rust and Python keep their existing behavior.

## Why

Ting’s `defer` verdict concerns the function being inlined. A positive verdict does not establish which operators
are legal at the destination. Inserting an expression that needs an async context can invalidate a caller, even
in the definition’s file. Conversely, reading a member named `await` does not suspend execution in these three
languages. Rejecting the spelling alone would refuse valid code.
