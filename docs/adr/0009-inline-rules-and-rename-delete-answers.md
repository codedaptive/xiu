# 0009: How inline rewrites a call, and what rename and delete answer

- Date: 2026-12-12
- Decided by: Designer-Xiu, while Bob was away, on the refactor lane's fifteen picks (refactor #1981) and the cli
  lane's eight (Coord-cli #1982). It is on Bob's review list, and he may change any of it.

## What changed in the spec
- **`SPEC-xiu-surface.md`, "Zone promises: refactor", new section "Inline":**
  - the language gate;
  - Ting's verdict and side effects;
  - what body may be inlined;
  - how a call's arguments are read and matched;
  - substitution and parentheses;
  - calls used as values and as statements;
  - the names a body may use away from its own file;
  - unverified sites;
  - `delete`;
  - line endings.
- **"Zone promises: ting", Answers:** B1's and C3's columns count UTF-16 units from 0.
- **"Zone promises: cli", new section "Rename and delete":**
  - incomplete and not-found answers;
  - the answer keys `unverified`, `chain` and `removed`;
  - a caller at file level;
  - checks before the first write;
  - batch ids;
  - where a cascade stops.

## Why, where the lanes' picks were changed
- **A one-statement body is inlined; refactor's picks 3 and 9 refused it.** The charter ("What it does" 5) inlines a
  function "whose body is one statement or one expression". A Python function has no tail expression, so refusing
  `return <expr>` would make Python inline impossible. `return` is taken off, so the inlined body never returns from
  the caller. A body with no value fits only a call whose value is discarded.
- **A call over several lines is read; refactor's pick 7 refused it.** Calls are read as byte spans, so a line break
  inside the argument list is no harder to read than a space. Formatted Rust often breaks a call's arguments over
  lines, and the charter replaces "every call".
- **A cascade that reaches a still-reached member exits 0; cli's pick 4 had exit 1.** The charter removes "whatever
  that leaves unreached"; a member something still reaches is where that ends. A18 describes it as the cascade
  stopping, and refactor already reports `Stopped` as an outcome, not a refusal.
- **A new rule, not asked: the names a body uses.** Moving a body into another file can name something that file
  does not import. The parse check passes, but the build breaks. Always-true 4 refuses a change Xiu cannot make
  safely, so this build refuses it. A later build can add the imports through C1 and C2.
- **`delete` with an unverified call site is refused.** The definition would still be called there.

## Why, where the picks stand
- **Exit 3 for another language** (refactor's question 11): A23 says exit 3, and the exit table's 3 includes "does not
  answer the question this command needs", which is Ting's C3 `Unsupported` for a language.
- **An incomplete part B answer is refused, and unverified places are listed** (cli pick 1). This repeats the ruling
  of 2026-12-10 (Orc-Xiu #247): Ting saw an unverified place; an incomplete answer means Ting did not see something.
- **Everything else** is the lanes' pick as written: each refuses what cannot be read safely (always-true 4), keeps
  every byte it does not change, and uses the conventions rename already uses.
