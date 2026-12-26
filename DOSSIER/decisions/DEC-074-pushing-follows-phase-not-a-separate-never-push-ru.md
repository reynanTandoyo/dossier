<!-- dossier-format: 1 -->
# DEC-074 · Pushing follows phase, not a separate never-push rule

- kind: decision
- status: approved
- created: 2026-12-27T00:46:36+01:00
- author: reyna
- via: reyna - claude
- approved: 2026-12-27T00:46:36+01:00 by reyna
- valid-from: 2026-12-27T00:46:36+01:00
- task: T-738
- standing: yes
- topic: todo
- history: 2026-12-27T00:46:36+01:00 reyna via reyna - claude: created
- history: 2026-12-27T00:46:36+01:00 reyna via reyna - claude: approved

## Decision

Pushing follows phase: in a cycle phase land pushes main, and with no cycle running an agent commits and pushes directly

## Reason

Owner, 2026-12-27: follow phase. The phase block in AGENTS.md and the old rule 6 of AGENTS.md contradicted each other

## Rejected

Never push, the owner decides when: it kept phase land from being used, so tasks were adopted by hand
