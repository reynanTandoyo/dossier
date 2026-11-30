<!-- dossier-format: 1 -->
# DIG-005 · Digest of T-634: Keywords 1: list shows the tags, a rule for search words, and a ranking benchmark

- kind: digest
- status: approved
- created: 2026-11-30T06:25:40+01:00
- author: reyna
- via: reyna - claude
- milestone: T-634
- tasks: T-634, T-635, T-636, T-637, T-642
- approved: 2026-11-30T06:27:36+01:00 by reyna
- valid-from: 2026-11-30T06:27:36+01:00
- history: 2026-11-30T06:25:40+01:00 reyna via reyna - claude: created
- history: 2026-11-30T06:27:36+01:00 reyna via reyna - claude: approved

## Summary

Version 1.4.3 makes the tags visible and gives the search a measurement (D58, D67).
Built: dossier list shows the tags of each entry as #tag words and, with --json, tags and topic; the planner rules say that a tag may be a search word the text lacks; tests/ranking_bench.rs prints how often the ranking finds the right entry in the project's own dossier.
Found: the rule told LLMs to reuse the tags in use and said dossier list shows them, but it did not.
Measured before any ranking change: related pairs found among the first ten 139 of 146; the 18 fixture searches found first 11 and in the first three 14.
Not built: a check that reports entries with neither tags nor links, because dossier check exits with an error and those entries are fine.
Checks: 2649 tests on Windows, 2653 on Linux (WSL) and CI passed.
