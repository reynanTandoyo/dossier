<!-- dossier-format: 1 -->
# DEC-055 · D55: Rules by role: a common block, help worker and help planner

- kind: decision
- status: approved
- created: 2026-11-26T20:04:51+01:00
- author: reyna
- via: reyna - claude
- approved: 2026-11-26T20:04:51+01:00 by reyna
- valid-from: 2026-11-26T20:04:51+01:00
- standing: yes
- topic: hooks
- supersedes: DEC-015
- code: src/agents
- related: DEC-056
- tags: agent-rules, worker
- distinct: FND-014
- history: 2026-11-26T20:04:51+01:00 reyna via reyna - claude: created
- history: 2026-11-26T20:04:51+01:00 reyna via reyna - claude: approved
- history: 2026-11-26T20:04:57+01:00 reyna via reyna - claude: changed — related DEC-056
- history: 2026-11-27T19:12:41+01:00 reyna via reyna - claude: changed — field tags
- history: 2026-11-29T21:02:58+01:00 reyna via reyna - claude: changed — distinct FND-014

## Decision

The rules for LLMs are split by role, as in todo. A common block of at most 8 lines is what every agent reads: `agents install` writes it into AGENTS.md, `help agents` prints it and the skill holds it. `help worker` (at most 7 lines) holds the rules of a worker: it writes nothing to the dossier and reports what it learned in its todo note. `help planner` holds every other rule. A test fails when the common block or the worker text grows past its limit. Claude Code hooks stay an extra, and there is no MCP server. (Owner, 2026-11-26.)

## Reason

Weak worker models follow long rules badly. The single rules text had 38 lines, about 1,070 tokens, and most of it is the business of the planner, so it could not be installed in a project that cheap workers work in.

## Rejected

One rules text with a part marked for workers: a worker would still have to read all of it.
