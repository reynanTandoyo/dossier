<!-- dossier-format: 1 -->
# DEC-068 · A finding does not store the git commit it was seen at; the overview page works

- kind: decision
- status: approved
- created: 2026-11-29T22:10:36+01:00
- author: reyna
- via: reyna - claude
- approved: 2026-11-29T22:10:36+01:00 by reyna
- valid-from: 2026-11-29T22:10:36+01:00
- tags: report,git,finding
- topic: entries
- history: 2026-11-29T22:10:36+01:00 reyna via reyna - claude: created
- history: 2026-11-29T22:10:36+01:00 reyna via reyna - claude: approved

## Decision

A finding does not store the git commit it was seen at; the overview page works out the commit from the date of the finding when it builds the page

## Reason

Tasks already record their commit and findings name their task; the planner writes findings after workers ran in worktrees that start at the last pushed commit (FND-013), so a stored hash would often be the wrong commit
