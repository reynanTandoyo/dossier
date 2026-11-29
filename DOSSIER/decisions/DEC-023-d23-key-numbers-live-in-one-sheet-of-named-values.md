<!-- dossier-format: 1 -->
# DEC-023 · D23: Key numbers live in one sheet of named values with units

- kind: decision
- status: approved
- created: 2026-11-25T07:33:27+01:00
- author: reyna
- via: reyna - claude
- approved: 2026-11-25T07:33:27+01:00 by reyna
- valid-from: 2026-11-25T07:33:27+01:00
- code: src/values.rs
- topic: entries
- tags: value, unit
- distinct: FND-007
- history: 2026-11-25T07:33:27+01:00 reyna via reyna - claude: created
- history: 2026-11-25T07:33:27+01:00 reyna via reyna - claude: approved
- history: 2026-11-25T20:40:55+01:00 reyna via reyna - claude: changed — field code
- history: 2026-11-25T20:45:12+01:00 reyna via reyna - claude: changed — field topic
- history: 2026-11-27T19:12:40+01:00 reyna via reyna - claude: changed — field tags
- history: 2026-11-29T21:02:58+01:00 reyna via reyna - claude: changed — distinct FND-007

## Decision

The project's key numbers live in one sheet of named values with units. Everything else refers to a value by name.

## Reason

One number written in five places is soon five numbers, and an LLM can't tell which one is current.
