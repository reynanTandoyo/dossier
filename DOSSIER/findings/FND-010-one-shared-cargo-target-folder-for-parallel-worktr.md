<!-- dossier-format: 1 -->
# FND-010 · One shared cargo target folder for parallel worktrees: every build writes target

- kind: finding
- status: approved
- created: 2026-11-25T07:34:44+01:00
- author: reyna
- via: reyna - claude
- approved: 2026-11-25T07:34:44+01:00 by reyna
- valid-from: 2026-11-25T07:34:44+01:00
- outcome: dead end
- task: T-401
- topic: todo
- related: FND-013, TOOL-005, FND-008
- tags: cargo, worktree, orchestration, test
- history: 2026-11-25T07:34:44+01:00 reyna via reyna - claude: created
- history: 2026-11-25T07:34:44+01:00 reyna via reyna - claude: approved
- history: 2026-11-25T20:45:14+01:00 reyna via reyna - claude: changed — field topic
- history: 2026-11-25T21:45:11+01:00 reyna via reyna - claude: changed — related FND-013
- history: 2026-11-25T21:45:11+01:00 reyna via reyna - claude: changed — related TOOL-005
- history: 2026-11-27T19:12:39+01:00 reyna via reyna - claude: changed — field tags
- history: 2026-11-29T20:30:50+01:00 reyna via reyna - claude: changed — related FND-008

## Observation

One shared cargo target folder for parallel worktrees: every build writes target/debug/dossier.exe, so one worker's tests could run another worker's program

## Evidence

Orchestration of 0.3.1, 2026-11-23; each worktree keeps its own target and is removed after the merge
