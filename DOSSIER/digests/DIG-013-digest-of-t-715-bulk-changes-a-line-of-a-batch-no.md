<!-- dossier-format: 1 -->
# DIG-013 · Digest of T-715: Bulk changes: a line of a batch no longer computes over the whole dossier (issue #2)

- kind: digest
- status: approved
- created: 2026-12-25T11:26:13+01:00
- author: reyna
- via: reyna - claude
- milestone: T-715
- tasks: T-715, T-716, T-717
- approved: 2026-12-25T11:41:02+01:00 by reyna
- valid-from: 2026-12-25T11:41:02+01:00
- history: 2026-12-25T11:26:13+01:00 reyna via reyna - claude: created
- history: 2026-12-25T11:41:02+01:00 reyna via reyna - claude: approved

## Summary

Version 1.10.2 finishes issue 2 (bulk changes are slow).
Measured with the release builds on 8,700 invented entries and 2,200 values on Windows, one line of a batch: decide from about 145 ms to 30 to 35 ms, learn from 105 to 150 ms to 33 to 35 ms, value set from 95 to 105 ms to 50 to 60 ms; link, found and set take as long as before.
Built: the ranking keeps the word stems of each entry for the run and counts only the words of the query; decide, learn and value set borrow the entries and copy none; value set looks for the name in the bytes of an entry first; a block and a field are found without copying the others.
Checked: the output and all 15,079 files were the same as with 1.10.1 on a copy of the same dossier; a test compares the ranking with the rule as it is written.
Found: writing the files of one change in parallel gained at most 15 percent for link and nothing for set and found, so it was not kept (FND-016).
Found: the time per line depends on the folder (about 13 against 20 ms for the same program), so two programs must each be measured in both folders.
Assumed and open: the times are from one PC that was also busy with other work.
