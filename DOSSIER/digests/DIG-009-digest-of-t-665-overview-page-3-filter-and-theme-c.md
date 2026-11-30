<!-- dossier-format: 1 -->
# DIG-009 · Digest of T-665: Overview page 3: filter and theme, code map, start here, tags, where the work stands, the commit of a finding

- kind: digest
- status: approved
- created: 2026-11-30T06:25:54+01:00
- author: reyna
- via: reyna - claude
- milestone: T-665
- tasks: T-665, T-666, T-667, T-668, T-669, T-670, T-671, T-672, T-673, T-674, T-675, T-681
- approved: 2026-11-30T06:27:36+01:00 by reyna
- valid-from: 2026-11-30T06:27:36+01:00
- history: 2026-11-30T06:25:54+01:00 reyna via reyna - claude: created
- history: 2026-11-30T06:27:36+01:00 reyna via reyna - claude: approved

## Summary

Version 1.7.0 adds controls and four parts to the overview page (D66, D68).
Decided and binding: no commit is stored on a finding; the card says which commit was the newest at the date of the finding and how many commits ago that was, worked out when the page is made.
Built: one inline script for a search box, a filter by kind, expand and collapse all and a light and dark button (the page is complete without it and loads nothing from outside); Start here; Where the work stands with a digest link for a finished milestone; Where the rules live in code; Tags.
Tested in a real browser: the search narrowed 94 cards to 10, the kind filter gave the 14 findings, expand opened all 94, the theme button switched the background.
Found: todo list --json has no milestone field, so the page asks todo once for each milestone: about 3 seconds on this project's 81 milestones.
Found: the CI machines have no todo, so a test that needs it must skip itself.
Checks: 2796 tests on Windows, 2800 on Linux (WSL) and CI passed.
