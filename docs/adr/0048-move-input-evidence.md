# 0048. Require evidence before changing a Go import or skipping a TypeScript config

- **Date:** 2026-12-29
- **Decided by:** Designer-Xiu, on Coord-cli’s request (#10012) and Coord-refactor’s questions via Orc-Xiu (#10015).

## What changed

`SPEC-xiu-surface.md` requires matching declared package names before replacing or deleting an unaliased Go
import and a verified use before inserting an import. The TypeScript and TSX project reader distinguishes an
absent config from an existing link or a file it cannot parse.

## Why

Go binds an unaliased import by the package declaration, not the last segment of the path. The absence of an
alias says nothing about that name. Adding an unused import can itself make a Go file fail to build.

A dangling link can look like an absent file to a general file reader. Skipping it or skipping unsupported JSONC
could select a parent config and change the import spelling. The current project reader therefore requires strict
JSON and refuses final links without following them. This is a limit of Xiu’s reader, not of TypeScript.
