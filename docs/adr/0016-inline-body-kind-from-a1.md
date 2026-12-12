# 0016: Inline tells an expression body from a statement by the definition's own source

- Date: 2026-12-12
- Decided by: Designer-Xiu, while Bob was away, on Coord-refactor's question about A21 on ccting 1.0.0
  (Coord-refactor #2263). It is on Bob's review list.

## What changed in the spec
`SPEC-xiu-surface.md`, "Zone promises: refactor", "Inline":
- cli also passes the definition's A1 source;
- "The body" says the body's kind comes from that source, and the substituted text from C3.

## Why
- **The problem.** Ting 1.0.0 takes `return` off a Python body (`def f(self): return 1` gives `1`), and C3 has no field
  saying which kind of body it was. So `return x + 1` and a bare line `x + 1` look alike. A function whose body is a
  bare line returns `None`; inlined as a value, the call would give the line's own value instead. Holding A21 until
  Ting changes would stall it.
- **Three ways out.** Coord-refactor offered three: Ting keeps `return`, Ting adds a kind field to C3, or Xiu reads the
  definition itself. The first two are Tessera's work on a shipped contract. The mission says to build what does not
  wait on Ting.
- **A1 already gives the definition's source,** and cli already asks A1 for the definition's lines (`--delete`). So the
  third way needs no new question to Ting and no change on Tessera's side. Reading only the kind from A1 keeps C3 as the
  source of the body text.
- **The interim Coord-refactor asked about falls away:** a Python body is never assumed to be an expression.
- **A kind field in C3 would still be cleaner.** It goes with XIU-C3-ARGS as one C3 request to Tessera, once Bob rules
  on that.
