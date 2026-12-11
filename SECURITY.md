# Security

Code Chi Xiu writes files on behalf of the agent that calls it, inside the repository it is pointed at. What it
writes, and how it keeps a write atomic and recoverable, is in `docs/spec/`. If you find a way to make it write
outside the repository, leave a file half-written, or restore the wrong bytes, please report it privately.

## Reporting a vulnerability

**Do not open a public issue.** Report it privately, either way:

- through GitHub's private vulnerability reporting:
  <https://github.com/codedaptive/xiu/security/advisories/new>;
- by email to <security@codedaptive.com>.

Please include the command affected, the release or commit, and steps to reproduce. Do not include secrets in a
report or an issue.

## What to expect

- **Within 3 working days:** we acknowledge the report.
- **Within 10 working days:** we tell you whether we confirm it and how serious we judge it.
- **Within 90 days of the report:** we publish the fix in a new release. A GitHub security advisory names the
  affected versions and credits you unless you ask us not to.

We work the problem privately until the fix is published. If a fix needs longer than 90 days, we agree a new date
with you before the 90 days run out. Please keep the report private until the fix is published or that date passes.

## Supported versions

Fixes go into the newest release only.
