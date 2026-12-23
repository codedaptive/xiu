# 0030: M3 open spec findings closed

- Date: 2026-12-23
- Decided by: Designer-Xiu, for Xiu 1.1.0 (milestone xiu 3, part 5), on Orc-Xiu's request #6352.

## What changed in the spec
`SPEC-xiu-surface.md`:
- "The hash guard" and "String edit" describe the guard and the string-edit planner without promising
  `check_base_hash` or `plan_string_edit`, which are crate-private (mkrnrzxy#1).
- "Batch, undo and recovery": files' planning refusals name the path without the item prefix; an `edit_file` item's
  edits planning refusal takes it (vxslrxzs#9).
- Python imports: the refusal text is `an import form the writer does not read`, as the code prints (knuqvkzx#4).
- "Errors" in files: public `slash_path`, the one home of the slash spelling; cli's copy goes (vxslrxzs#6, house
  rule 1).
- Inline capture: a name after `.` in an argument is not a name it carries (yuqqsoyl#1).

## Interface notes already in the spec
The docs seat wrote the spec lines for these interface changes after their squashes landed; this ADR records them
as decided, with ADRs 0025, 0026 and 0028 where those cover them: kllllytp#13, kmtwkmtn#1, knuqvkzx#5, lspqwlpw#7,
lxsutokm#1, mruswvlq#1, nwuzymnu#1, owqnqywo#3, pnvysnyv#4, pzwwvuyz#2 #6, qwvwrzpl#2, rplrvxyq#3, rqyzxomq#12,
rxkuurws#5, snkxrzxp#5, sqntywnw#3, tltznqtw#1 #2, tqozquuv#9, tzrkklru#2, uytymtqw#6, vsyxvsxu#2, vxslrxzs#12,
wrtvomul#1, wzwywvrk#1, xktpukxt#1, xpnqqywr#7, xrwzoqmn#4, xswumopp#8, xtmzrony#2, ytrlwzuu#6, yvlpyskq#5,
zrtwyorp#2, zsluotuk#2, zsnmnkko#1, rpwkmolz#4.

## Why
- The spec promises only public surface, and says what the code prints.
- One function per job, in the lowest crate its callers share (house rule 1).
