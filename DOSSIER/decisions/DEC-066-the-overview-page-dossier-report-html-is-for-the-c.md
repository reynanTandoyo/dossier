<!-- dossier-format: 1 -->
# DEC-066 · The overview page (dossier report --html) is for the current project only: no al

- kind: decision
- status: approved
- created: 2026-11-29T22:07:21+01:00
- author: reyna
- via: reyna - claude
- approved: 2026-11-29T22:07:21+01:00 by reyna
- valid-from: 2026-11-29T22:07:21+01:00
- tags: report,overview-page
- topic: entries
- history: 2026-11-29T22:07:21+01:00 reyna via reyna - claude: created
- history: 2026-11-29T22:07:21+01:00 reyna via reyna - claude: approved

## Decision

The overview page (dossier report --html) is for the current project only: no all-projects page and no link graph; it is written to DOSSIER/.state/report/ with its own ignore file

## Reason

The owner wants the page to help him and his colleagues see the project they work in; one project never shows another's entries (R-CONF-4), a graph of about a hundred entries is a tangle, and git already tracks most of .state so the page needs its own ignored folder
