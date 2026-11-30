<!-- dossier-format: 1 -->
# DIG-007 · Digest of T-643: Overview page 1: dossier report --html with header, needs you, last 7 days and decisions

- kind: digest
- status: approved
- created: 2026-11-30T06:25:54+01:00
- author: reyna
- via: reyna - claude
- milestone: T-643
- tasks: T-643, T-644, T-645, T-646, T-647, T-648, T-649, T-650, T-651, T-654
- approved: 2026-11-30T06:27:36+01:00 by reyna
- valid-from: 2026-11-30T06:27:36+01:00
- history: 2026-11-30T06:25:54+01:00 reyna via reyna - claude: created
- history: 2026-11-30T06:27:36+01:00 reyna via reyna - claude: approved

## Summary

Version 1.6.0 adds the overview page and a hint for tags (D66, R-WRITE-19).
Decided and binding: dossier report --html writes one page for the current project only, with no graph and no all-projects page, to DOSSIER/.state/report/index.html with its own .gitignore; it loads nothing from outside and writes no entry, no journal line and no lock.
Built: the page shows a header with counts, Needs you, Last 7 days and Decisions in force by topic; every value is escaped and the text of an entry is shown as text; --out, --open and --json work; the planner rules name the command.
Built: a command that writes an entry with a new tag that looks like a tag in use (ssh-session next to ssh) adds a warning that names those tags.
Found: Needs you listed confirmed and wrong assumptions as open until the filter on state open was added, as status has it.
Method: the planner wrote a compiling skeleton first, so each part of the page was one file for one worker.
Checks: 2714 tests on Windows, 2718 on Linux (WSL) and CI passed.
