# 0043. Distinguish declared names, written receivers and body uses

- **Date:** 2026-12-29
- **Decided by:** Designer-Xiu and Ting under M3, confirmed through Creator (#9761).

## What changed

`SPEC-ting-xiu.md` names the Go C1 field `package_name` and the B1/B2 `completeness` object. It distinguishes
written receiver text from an implicit receiver's `null` and settles the two C3 cases left open in 0042. Xiu
continues to select TypeScript import spelling from the importer's resolution mode.

## Why

A Go package can have a different name from its folder. A verified reference does not prove that Ting found
all references. A written receiver is source text, not an omitted parameter. Declaring a type parameter or a
private binding does not mean the function body uses it. The answers need to preserve those distinctions so
Xiu can test both successful changes and refusals without assuming live support.
