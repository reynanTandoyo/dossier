<!-- dossier-format: 1 -->
# DIG-004 · Digest of T-627: A pair that only looks alike can be marked distinct, so sweep stops listing it

- kind: digest
- status: approved
- created: 2026-11-30T06:25:39+01:00
- author: reyna
- via: reyna - claude
- milestone: T-627
- tasks: T-627, T-628, T-629, T-630, T-631, T-632
- approved: 2026-11-30T06:27:36+01:00 by reyna
- valid-from: 2026-11-30T06:27:36+01:00
- history: 2026-11-30T06:25:39+01:00 reyna via reyna - claude: created
- history: 2026-11-30T06:27:36+01:00 reyna via reyna - claude: approved

## Summary

Version 1.4.2 lets a pair of entries that only look alike be marked as not the same (D65).
Decided and binding: link <A> <B> --as distinct writes the field distinct on both entries; sweep skips such a pair; no other command shows the mark, so search results get no noise.
Built: the field has its place in the entry file and check reports a distinct field that names a missing entry; link takes --as distinct; sweep prints the rule for it; the planner rules name it.
Found: sweep ranks every pair of entries, so its list never ends (500 pairs); only the top of it is worth judging, and a mark is the only way to stop a judged pair from coming back.
Found: linking or marking an approved lesson makes dossier check say "changed after approval"; a person's reviewed clears it.
Done on this project: 15 pairs linked, 5 marked distinct.
Checks: 2642 tests on Windows, 2646 on Linux (WSL) and CI passed.
