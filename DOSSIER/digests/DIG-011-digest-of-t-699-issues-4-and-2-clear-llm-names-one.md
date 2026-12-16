<!-- dossier-format: 1 -->
# DIG-011 · Digest of T-699: Issues #4 and #2: clear LLM names, one dossier for all worktrees, a fast command on big dossiers

- kind: digest
- status: approved
- created: 2026-12-16T09:53:48+01:00
- author: reyna
- via: reyna - claude
- milestone: T-699
- tasks: T-699, T-698, T-700, T-701
- approved: 2026-12-16T10:00:57+01:00 by reyna
- valid-from: 2026-12-16T10:00:57+01:00
- history: 2026-12-16T09:53:48+01:00 reyna via reyna - claude: created
- history: 2026-12-16T10:00:57+01:00 reyna via reyna - claude: approved

## Summary

Version 1.10.0 (not released yet) fixes issue 4 and the reading half of issue 2.
Built: an unknown writer name is refused with a message that gives a working --agent "<person> - claude" example (that form needs no registration, D34); people add --llm accepts "<person> - <name>" for the person it adds; the planner rules say so.
Built: from a linked git worktree dossier works on the DOSSIER folder of the main checkout, as todo does for TODO.md, so IDs, the lock and the journal are in one place; where names the worktree, --dossier is never redirected, and a path typed in the worktree is stored as a path of the main checkout (R-PLACE-9, D72; D72 is written in requirements.md and not yet recorded as a decision entry).
Found: store::get compared the name of a file only after a system call on every file of the folder; one link on 6,500 entries went from 0.55 s to 0.10 s.
Built: a batch keeps one snapshot of the entries, tx patches it after each change and a longer journal (another writer) drops it; a batch line went from 0.43 s to 0.026 s and 1,000 links from 278 s to 26 s, with the same files as the same commands run one by one (test).
Found: links::contradictions compared every pair of entries; status on 6,500 entries went from 152 s to 2.8 s.
Found: the rest of a batch line is about 15 file writes for each change; fsync is not the cause (measured without it).
Found: a new program file makes the first read of thousands of files slow (up to 40 s) while the virus scanner looks at it; not a fault of the code.
Assumed and open: nobody edits entry files by hand while a batch runs (a hand edit is not noticed by the snapshot; tx still refuses to overwrite a changed file).
Not done: sweep (108 s), one command in its own process still reads every entry (0.7 to 1.9 s), fewer files per change (T-702 to T-704). Issue 2 stays open.
