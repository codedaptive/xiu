# ting

`ting` is the only place Xiu talks to Code Chi Ting (`docs/spec/SPEC-ting-xiu.md`). It answers two questions:

- is `ccting` available: found on PATH, and `ccting --version` exits 0;
- does Ting answer a part, A, B or C, of the spec: every command of the part answers `--help` with exit 0.

The rule is `src/decide.rs` and the probe is `src/probe_args.rs`. The spec names no detection rule yet, so change only those two files when it does.

One public symbol per file, each with a sibling `_tests.rs` where it has pure behaviour.

Unit tests (`jin check ting-unit`) are given Ting's answers: the lookup and the probe are passed in, and no test runs `ccting`.

`tests/availability.rs` (ZIT, `jin check ting-zone`) runs the real lookup on a PATH holding one empty directory.

Build and test only through `make zone-test-one` or `ccjin`. The root `Cargo.lock` is Orc-Xiu's.
