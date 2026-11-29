<!-- dossier-format: 1 -->
# DEC-036 · D36: Project folders and the team dossier are git repositories

- kind: decision
- status: approved
- created: 2026-11-25T07:33:28+01:00
- author: reyna
- via: reyna - claude
- approved: 2026-11-25T07:33:28+01:00 by reyna
- valid-from: 2026-11-25T07:33:28+01:00
- code: src/gitcommit.rs
- topic: team
- related: DEC-013, ASM-004, DEC-004, DEC-030
- tags: git, team-dossier
- history: 2026-11-25T07:33:28+01:00 reyna via reyna - claude: created
- history: 2026-11-25T07:33:28+01:00 reyna via reyna - claude: approved
- history: 2026-11-25T20:40:56+01:00 reyna via reyna - claude: changed — field code
- history: 2026-11-25T20:45:13+01:00 reyna via reyna - claude: changed — field topic
- history: 2026-11-25T21:45:13+01:00 reyna via reyna - claude: changed — related DEC-013
- history: 2026-11-25T21:45:14+01:00 reyna via reyna - claude: changed — related ASM-004
- history: 2026-11-27T19:12:40+01:00 reyna via reyna - claude: changed — field tags
- history: 2026-11-29T20:30:50+01:00 reyna via reyna - claude: changed — related DEC-004
- history: 2026-11-29T20:30:50+01:00 reyna via reyna - claude: changed — related DEC-030

## Decision

Project folders and the team dossier are git repositories. `dossier` commits its own changes in the team dossier (R-TEAM-6) and never pushes; in a project folder `DOSSIER/` is committed with the project's work, like `TODO.md`. (Owner, 2026-11-21.)

## Reason

One history for the work, the tasks and the knowledge.
