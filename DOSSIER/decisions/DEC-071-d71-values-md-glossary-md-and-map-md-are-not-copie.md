<!-- dossier-format: 1 -->
# DEC-071 · D71: values.md, glossary.md and map.md are not copied before each change

- kind: decision
- status: approved
- created: 2026-11-30T19:26:59+01:00
- author: reyna
- via: reyna - claude
- approved: 2026-11-30T19:26:59+01:00 by reyna
- valid-from: 2026-11-30T19:26:59+01:00
- standing: yes
- tags: snapshot,history,value,glossary,map
- topic: files
- code: src/tx.rs, src/snapshot.rs
- history: 2026-11-30T19:26:59+01:00 reyna via reyna - claude: created
- history: 2026-11-30T19:26:59+01:00 reyna via reyna - claude: approved
- history: 2026-11-30T19:27:06+01:00 reyna via reyna - claude: changed — field tags

## Decision

D71: The tool saves no snapshot of values.md, glossary.md and map.md before a change; snapshots of entry files are kept as before.

## Reason

A full copy of the whole file before every change grows with the square of the number of values: a bulk import of 1,830 values made about 790 MB of copies (issue #1). Each value block keeps its own history lines with every value it had, and git keeps the files.

## Rejected

Saving only the changed blocks (still grows, and more code for diff and restore); compressing the copies (still grows).
