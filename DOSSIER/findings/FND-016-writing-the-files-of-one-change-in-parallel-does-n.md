<!-- dossier-format: 1 -->
# FND-016 · Writing the files of one change in parallel does not make a batch faster

- kind: finding
- status: approved
- created: 2026-12-25T11:13:03+01:00
- author: reyna
- via: reyna - claude
- approved: 2026-12-25T11:13:03+01:00 by reyna
- valid-from: 2026-12-25T11:13:03+01:00
- outcome: dead end
- task: T-704
- topic: files
- revisit-if: the history format changes so that a change writes fewer files
- code: src/tx.rs, src/atomic.rs
- history: 2026-12-25T11:13:03+01:00 reyna via reyna - claude: created
- history: 2026-12-25T11:13:03+01:00 reyna via reyna - claude: approved

## Observation

Writing and flushing the files of one change at the same time, before renaming them in order, makes a link in a batch at most 15% faster and set and found not at all; a hard link for the history copy gave about the same in a small benchmark. Even without any flush a link costs 8 to 10 ms of file operations

## Evidence

Two builds with equal settings, each run in both of two copies of an invented dossier of 8,700 entries on Windows. The time per line depended more on the folder (about 20 against 13 ms) than on the program, so a comparison without swapping the folders misleads
