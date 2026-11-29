<!-- dossier-format: 1 -->
# DEC-065 · A pair of entries that look alike but are not the same is marked distinct: link

- kind: decision
- status: approved
- created: 2026-11-29T20:33:43+01:00
- author: reyna
- via: reyna - claude
- approved: 2026-11-29T20:33:43+01:00 by reyna
- valid-from: 2026-11-29T20:33:43+01:00
- tags: sweep,link
- topic: search
- related: DEC-063, DEC-053
- history: 2026-11-29T20:33:43+01:00 reyna via reyna - claude: created
- history: 2026-11-29T20:33:43+01:00 reyna via reyna - claude: approved
- history: 2026-11-29T21:03:10+01:00 reyna via reyna - claude: changed — related DEC-063
- history: 2026-11-29T21:03:10+01:00 reyna via reyna - claude: changed — related DEC-053

## Decision

A pair of entries that look alike but are not the same is marked distinct: link <A> <B> --as distinct writes the field distinct on both, sweep no longer lists the pair, and search and brief do not show it

## Reason

sweep ranks every pair of entries, so without a mark for looked at and not a duplicate the same pairs return at the top each time; linking them would put unrelated entries into each other's search results
