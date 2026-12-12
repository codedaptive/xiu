# Charter: Code Chi Xiu

Loop 1, 2026-11-28. New. The owner: "xiu is the new tool; it get's a charter based on exactly this set of edit tools" (Gortex's).

---

**What it is.** Code Chi Xiu (`ccxiu`, launcher `codechi edit`) changes source code by name. It edits one function or type, renames, moves, inlines or deletes code across files, and writes several changes as one, without the agent reading whole files first.

**Why.** To change ten lines, an agent reads the whole file, edits it, and often reads it again, and the file stays in its context on every later turn. Xiu takes the symbol's name and its old and new text, and touches nothing else.

**What it does.**

1. `ccxiu edit <symbol>` replaces one symbol's source, given its old text and its new text. A file whose line endings differ from the text given (LF or CRLF) still matches, and the new text is written with the file's own line endings.
2. `ccxiu edit-file <path>` replaces an exact string in any file (source, config, docs) with no read first. `ccxiu write <path>` creates or overwrites a whole file.
3. `ccxiu rename <symbol> <new name>` renames a symbol and every reference to it, across files. That covers the definition, every use, and test names that contain it. Only whole identifiers are renamed, so renaming `Get` leaves `GetUser` alone.
4. `ccxiu move <symbol> <file>` moves a function, method, type, variable or constant to another file. It rewrites every qualified reference and the imports, and creates the target file if it is missing.
5. `ccxiu inline <symbol>` replaces every call of a function whose body is one statement or one expression with that body. With `--delete`, it then removes the declaration.
6. `ccxiu delete <symbol>` removes code that nothing reaches. `--cascade preview` or `--cascade apply` then removes, step by step, whatever that leaves unreached.
7. `ccxiu batch` applies symbol edits, string edits, file moves and file deletes as one change, and keeps a record of how to undo it.
8. Every command takes `--dry-run`, which writes nothing and returns exactly what would change.
9. Ends with an exit code: 0 done; 1 refused; 2 the command could not be read; 3 Code Chi Ting is not available; 4 the file changed since the hash given; 5 the disk failed, with nothing left half-written.

**What it does not do.** Read or index code: it asks Code Chi Ting where each symbol is and what refers to it. Write git history: Code Chi Wuji does. Check rules or run tests: Code Chi Tao and Code Chi Jin do, on the changed code like any other change. Decide which paths an agent may change: the caller decides, and when the caller gives the paths it may write, Xiu refuses any change outside them before writing anything.

**What is always true.**

1. Every write may carry the hash of the file as the caller last saw it, and is refused if the file on disk no longer matches. Every success returns the file's new hash, so the next edit needs no read.
2. A write is atomic: a temporary file is renamed into place. A rename, move, inline, delete or batch either lands in full or changes nothing.
3. Before anything is written, every target line is checked against the file on disk, and every changed file must still parse.
4. A change Xiu cannot make safely is refused, with the reason, and changes nothing. For an inline, that means a body that defers, starts concurrent work, captures surrounding variables, returns several values, or has an argument with side effects. For a delete, it means a symbol that something still reaches, or that only tests reach, unless asked.
5. Every write tells Code Chi Ting which files changed, so its next answer includes them.
6. It works the same on macOS, Linux and Windows.

**With the others.** Code Chi Ting gives every symbol's place, references and hash; without Ting, the symbol commands report "not available", while `edit-file` and `write` still work. Code Chi Dan's zone guard checks the paths of Xiu's calls before they run, the same way it checks the agent's own Edit and Write.

**What it needs.** Code Chi Ting. Nothing from Code Chi Tao, Code Chi Jin, Code Chi Wuji or Code Chi Dan.

**How we know it works.** An agent changes a function, or renames a symbol across files, without reading a file it does not change, and no edit overwrites a change it had not seen.

---

## Draft notes (not part of the charter)

- **Source.** Gortex's edit tools (github.com/zzet/gortex, Apache-2.0, `docs/mcp.md` L368-375, L662): `edit_symbol`, `edit_file`, `write_file`, `rename_symbol`, `move_symbol`, `inline_symbol`, `safe_delete_symbol` and `batch_edit`. The details carried over are line-ending tolerance, the whole-identifier rename, the refusal list for inline, the cascade on delete, and durable rollback receipts.
- **Left out, as not edit tools:** `preview_edit` and `simulate_chain`. These are speculative edits on an overlay with an impact report, and that impact report is Ting's job. They could come later as `--dry-run` plus a question to Ting.
- **Gortex limits these to Go:** `move` and `inline`. The charter states them for every language. Which languages come first is the team's call.
- **Name:** the owner, 2026-11-28. 修 (xiū) means to trim and to repair, and is the "cultivate" of 修炼.
- **When:** after Ting, because Xiu depends on Ting's symbol ids, line ranges and hashes. Until then, agents read only the symbol's lines (Read with an offset and limit, using the lines Ting gives) and then use their normal Edit. That is option 3 of 2026-11-28.
- **My calls, least sure first:**
  - Exit code 4 for a changed file, kept apart from "refused" so a caller can re-fetch and retry.
  - The walls are guarded by Dan's PreToolUse hook on Xiu's MCP calls, not by Xiu itself.
