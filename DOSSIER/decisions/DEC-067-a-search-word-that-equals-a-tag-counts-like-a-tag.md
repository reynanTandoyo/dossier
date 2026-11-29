<!-- dossier-format: 1 -->
# DEC-067 · A search word that equals a tag counts like a tag, with weight 3, in every ranki

- kind: decision
- status: approved
- created: 2026-11-29T22:10:36+01:00
- author: reyna
- via: reyna - claude
- approved: 2026-11-29T22:10:36+01:00 by reyna
- valid-from: 2026-11-29T22:10:36+01:00
- tags: tag,ranking,search
- topic: search
- history: 2026-11-29T22:10:36+01:00 reyna via reyna - claude: created
- history: 2026-11-29T22:10:36+01:00 reyna via reyna - claude: approved

## Decision

A search word that equals a tag counts like a tag, with weight 3, in every ranking path (search, decide, learn, brief --task): stronger than a word in the text, weaker than a word in the title and weaker than a link

## Reason

The owner sees a tag as a weak link that groups entries and helps an LLM search and link; today a tag only counts when the query itself names tags, so the tags the LLMs write are ignored by brief --task and by a plain search
