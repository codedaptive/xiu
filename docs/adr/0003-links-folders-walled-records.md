# 0003: Links, folders, and records left outside the walls

- Date: 2026-12-10
- Decided by: Designer-Xiu, while Bob is away, answering the files and cli lanes and Orc-Xiu (#1018, #1035, #1072,
  #1075, #1077, #1121). The spec said nothing on these points, and the lanes' work and a cli test on `develop` waited
  on them. They are on Bob's review list, and he may change any of them.

## What changed in the spec
- **`SPEC-xiu-surface.md`, "Writing".** The batch record keeps a link's link text, not the bytes it leads to.
- **`SPEC-xiu-surface.md`, a new section "Paths, links and folders":**
  - the root is checked before the walls, and `.xiu/` must resolve inside the root;
  - a link is decided by looking at the path without following it, recorded by its text, and put back as a link;
  - moving and deleting a link act on the link, and a link whose target is gone can be deleted;
  - on Windows, putting back a link is refused whole;
  - a write creates missing parent folders inside the root and the walls, and what is refused around folders;
  - a dry run gives the real run's answer;
  - a walled run leaves a record outside its walls whole and refuses only calls that overlap it.

## Why
- **Links.** The files crate recorded a link's target bytes, so an undo wrote a regular file where the link was and
  copied bytes into the repository from wherever the link led (Orc-Xiu #1016, sev 1). Recording the link text and
  putting the link back means nothing outside the repository is read. Deciding "link or not" the same way when a batch
  is prepared and when it is undone stops a regular file passing as a link by holding the same text.
- **The root first.** The root is a boundary for every session. The walls are only a zone's share of it. A path that
  leads out of the repository is refused even where no walls are set.
- **Folders.** The charter's item 2 says a write creates. A move's destination already created its folders (cli #714).
  A missing folder is not a failure of the disk, so exit 5 stays for a disk that actually failed. A folder where a file
  was expected is the caller's mistake, so it is refused with exit 1.
- **A dry run's answer.** The surface already said a dry run answers as the real run does. The files crate checks the
  same cases for both, so the cli reads no files of its own.
- **Records outside the walls.** Before this, one pending record outside a zone's walls stopped every call in that
  zone until someone recovered it from a session without walls. Leaving that record whole keeps the promise that a
  walled run touches nothing outside its walls. Refusing only calls that overlap it keeps a batch from being written
  over an unfinished one, while the rest of the zone goes on.

## Held for Bob
These are not in this change: the batch record's lifecycle and the `recovered` key, the parse-position text, the
charter's cascade line (line 28) and its path line, and the Ting contract confirmations.
