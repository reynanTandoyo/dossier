<!-- dossier-format: 1 -->
# DEC-070 · D70: Links, tags and topic are not part of the approved content of an entry

- kind: decision
- status: approved
- created: 2026-11-30T19:24:01+01:00
- author: reyna
- via: reyna - claude
- approved: 2026-11-30T19:24:01+01:00 by reyna
- valid-from: 2026-11-30T19:24:01+01:00
- standing: yes
- tags: approval,link,tag,metadata
- topic: approval
- code: src/approval.rs
- history: 2026-11-30T19:24:01+01:00 reyna via reyna - claude: created
- history: 2026-11-30T19:24:01+01:00 reyna via reyna - claude: approved

## Decision

D70: The approval checksum of a lesson, how-to, tool or digest leaves out the fields related, refines, refined-by, contradicts, distinct, tags and topic; changing them does not make the entry changed after approval, and an LLM's change of only these fields does not take it back to draft. The code field stays part of the approved content.

## Reason

A link, a tag or a topic says how an entry is found and connected, not what it says; counting them made 1,109 approved lessons and how-tos fail dossier check after a bulk link (issue #3). A code pointer stays part of the approved content, because it decides which files the entry is shown for.

## Rejected

Letting link and set record a new approval checksum for these fields (each command that writes metadata would have to remember it); counting code as metadata too (an LLM could move an approved rule onto other files without a person's yes).
