<!-- dossier-format: 1 -->
# DIG-003 · Digest of T-563: Said-by: an LLM carries out its person's decision, and nobody needs a terminal

- kind: digest
- status: approved
- created: 2026-11-30T06:25:39+01:00
- author: reyna
- via: reyna - claude
- milestone: T-563
- tasks: T-563, T-564, T-565, T-566, T-567, T-568, T-569, T-570, T-571, T-572, T-573, T-574, T-575, T-576, T-577, T-578, T-579, T-580, T-581, T-582, T-583, T-584, T-585
- approved: 2026-11-30T06:27:36+01:00 by reyna
- valid-from: 2026-11-30T06:27:36+01:00
- history: 2026-11-30T06:25:39+01:00 reyna via reyna - claude: created
- history: 2026-11-30T06:27:36+01:00 reyna via reyna - claude: approved

## Summary

Version 1.4.1 lets an LLM carry out the last decisions that still needed a terminal, after its person's yes (D57).
Decided and binding: supersede, value approve, value reject, team member remove and team name remove take --said-by <person>; the entry, history and journal name the person and the LLM; a worker session is still refused.
Built: the four small tasks T-582 to T-585, and the help lines of approve, remove, accept, decline and refute no longer say that a terminal is needed.
Found: the first worker of T-582 stopped because a line of the requirements read as if supersede stayed person-only; the line said "not covered in 1.3.1, planned, same pattern", so the planner corrected the spec and ran the task again.
Still for a person only: close, and the warnings that delivered and promote ask a person to confirm.
Checks: 2635 tests on Windows, 2639 on Linux (WSL) and CI passed.
