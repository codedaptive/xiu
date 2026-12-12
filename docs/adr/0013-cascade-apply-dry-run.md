# 0013: How `delete --cascade apply --dry-run` judges members it has not removed

- Date: 2026-12-12
- Decided by: Designer-Xiu, while Bob was away, confirming what the cli lane built in fix-forward nvwzwtmr#1
  (cli #2124). It is on Bob's review list.

## What changed in the spec
`SPEC-xiu-surface.md`, "Zone promises: cli", "Rename and delete": a new bullet on `--cascade apply --dry-run`.

## Why
- Every command's `--dry-run` "returns the same answer as a real run, with each change planned" (Commands). A real
  cascade asks B2 again after each removal, once Ting has been told of it. A dry run writes nothing, so Ting never
  sees those removals.
- Taking earlier chain members' calls as gone is what Ting would report after the real removals, as far as the
  dry run can know. Every other reason a real run stops still applies.
- The one difference the dry run cannot see is a caller nested inside a removed member under its own id. That only
  makes the dry run stop sooner, so a preview never promises a removal the real run would refuse.
