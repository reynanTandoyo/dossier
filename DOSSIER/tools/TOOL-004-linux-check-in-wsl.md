<!-- dossier-format: 1 -->
# TOOL-004 · Linux check in WSL

- kind: tool
- status: approved
- created: 2026-11-25T07:34:45+01:00
- author: reyna
- via: reyna - claude
- type: command
- location: wsl -d FedoraLinux-44
- topic: release
- related: LES-003, FND-008
- tags: wsl, linux, test, release
- approved: 2026-11-29T19:48:06+01:00 by reyna
- valid-from: 2026-11-29T19:48:06+01:00
- history: 2026-11-25T07:34:45+01:00 reyna via reyna - claude: created
- history: 2026-11-25T20:45:14+01:00 reyna via reyna - claude: changed — field topic
- history: 2026-11-25T21:45:11+01:00 reyna via reyna - claude: changed — related LES-003
- history: 2026-11-25T21:45:11+01:00 reyna via reyna - claude: changed — related FND-008
- history: 2026-11-27T19:12:38+01:00 reyna via reyna - claude: changed — field tags
- history: 2026-11-29T19:48:06+01:00 reyna via reyna - claude: approved

## Purpose

Runs fmt, clippy and the tests of a tag or branch on Linux in a temporary clone before a release.
