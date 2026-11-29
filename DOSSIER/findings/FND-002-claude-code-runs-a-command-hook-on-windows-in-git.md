<!-- dossier-format: 1 -->
# FND-002 · Claude Code runs a command hook on Windows in Git Bash, or in PowerShell when Gi

- kind: finding
- status: approved
- created: 2026-11-25T07:34:44+01:00
- author: reyna
- via: reyna - claude
- approved: 2026-11-25T07:34:44+01:00 by reyna
- valid-from: 2026-11-25T07:34:44+01:00
- task: T-416
- software: Claude Code
- code: src/hooks.rs
- topic: hooks
- related: DEC-039, FND-012, FND-003
- tags: claude-code, hook, windows, git-bash
- history: 2026-11-25T07:34:44+01:00 reyna via reyna - claude: created
- history: 2026-11-25T07:34:44+01:00 reyna via reyna - claude: approved
- history: 2026-11-25T20:40:57+01:00 reyna via reyna - claude: changed — field code
- history: 2026-11-25T20:45:14+01:00 reyna via reyna - claude: changed — field topic
- history: 2026-11-25T21:45:12+01:00 reyna via reyna - claude: changed — related DEC-039
- history: 2026-11-27T19:12:38+01:00 reyna via reyna - claude: changed — field tags
- history: 2026-11-29T20:30:50+01:00 reyna via reyna - claude: changed — related FND-012
- history: 2026-11-29T20:30:50+01:00 reyna via reyna - claude: changed — related FND-003

## Observation

Claude Code runs a command hook on Windows in Git Bash, or in PowerShell when Git Bash is not installed; the hook field shell chooses bash or powershell

## Evidence

code.claude.com/docs/en/hooks, read 2026-11-24
