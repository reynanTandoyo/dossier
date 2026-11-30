<!-- dossier-format: 1 -->
# DIG-006 · Digest of T-638: Keywords 2: tag words count in the ranking, and the tags in use can be counted

- kind: digest
- status: approved
- created: 2026-11-30T06:25:40+01:00
- author: reyna
- via: reyna - claude
- milestone: T-638
- tasks: T-638, T-639, T-640, T-641, T-652, T-653
- approved: 2026-11-30T06:27:36+01:00 by reyna
- valid-from: 2026-11-30T06:27:36+01:00
- history: 2026-11-30T06:25:40+01:00 reyna via reyna - claude: created
- history: 2026-11-30T06:27:36+01:00 reyna via reyna - claude: approved

## Summary

Version 1.5.0 lets the words of tags help search (D67), and counts the tags in use.
Decided and binding: a search word that equals a tag or has the stem of a word of a tag counts three times its weight in search, decide, learn and brief --task; stronger than a word in the text, weaker than one in the title and weaker than a link.
Built: the ranking counts tag words; dossier topics --tags lists the tags with their counts and marks tags that look alike (team and team-dossier); the planner rules name it.
Found: counting every tag word made search slightly worse (a tag such as entry-file matched the word entries and pushed the right entry down), so a tag word counts only where the title and text do not hold the word.
Measured after: related pairs found among the first ten 141 of 146; searches found first 10 of 18 and in the first three 14 of 18.
Found: brief --task ignored the tags because it took them from task fields that no task has.
Four test expectations changed their order because their fixtures carry tags that hold query words.
Checks: 2666 tests on Windows, 2670 on Linux (WSL) and CI passed.
