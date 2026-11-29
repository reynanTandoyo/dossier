<!-- dossier-format: 1 -->
# DEC-069 · A names check before commit is built: dossier names-check scans the lines about

- kind: decision
- status: approved
- created: 2026-11-29T22:10:36+01:00
- author: reyna
- via: reyna - claude
- approved: 2026-11-29T22:10:36+01:00 by reyna
- valid-from: 2026-11-29T22:10:36+01:00
- tags: confidential,hook,names-check
- topic: team
- history: 2026-11-29T22:10:36+01:00 reyna via reyna - claude: created
- history: 2026-11-29T22:10:36+01:00 reyna via reyna - claude: approved

## Decision

A names check before commit is built: dossier names-check scans the lines about to be committed for the confidential terms in a private list file of each person, kept outside every repository, and an optional pre-commit hook runs it

## Reason

It enforces by machine that test data in the public repositories is invented, and the list of terms must never be committed to a public repository
