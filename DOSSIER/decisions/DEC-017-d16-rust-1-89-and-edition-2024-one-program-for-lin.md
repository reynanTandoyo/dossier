<!-- dossier-format: 1 -->
# DEC-017 · D16: Rust 1.89 and edition 2024; one program for Linux and one for Windows

- kind: decision
- status: approved
- created: 2026-11-25T07:33:27+01:00
- author: reyna
- via: reyna - claude
- approved: 2026-11-25T07:33:27+01:00 by reyna
- valid-from: 2026-11-25T07:33:27+01:00
- code: Cargo.toml
- topic: release
- related: TOOL-003, LES-003
- tags: rust, release, windows, linux
- distinct: FND-011
- history: 2026-11-25T07:33:27+01:00 reyna via reyna - claude: created
- history: 2026-11-25T07:33:27+01:00 reyna via reyna - claude: approved
- history: 2026-11-25T20:40:54+01:00 reyna via reyna - claude: changed — field code
- history: 2026-11-25T20:45:12+01:00 reyna via reyna - claude: changed — field topic
- history: 2026-11-25T21:45:11+01:00 reyna via reyna - claude: changed — related TOOL-003
- history: 2026-11-27T19:12:39+01:00 reyna via reyna - claude: changed — field tags
- history: 2026-11-29T20:30:51+01:00 reyna via reyna - claude: changed — related LES-003
- history: 2026-11-29T21:02:58+01:00 reyna via reyna - claude: changed — distinct FND-011

## Decision

Rust 1.89 or newer, edition 2024. One program for Linux x64 (the server, where the work is done) and one for Windows 10/11 x64 (remote mode, and local dossiers). Same code rules as `todo`.

## Reason

One toolchain for all the team's tools.
