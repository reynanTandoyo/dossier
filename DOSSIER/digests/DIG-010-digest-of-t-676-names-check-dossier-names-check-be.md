<!-- dossier-format: 1 -->
# DIG-010 · Digest of T-676: Names check: dossier names-check before a commit, with a private list of terms

- kind: digest
- status: approved
- created: 2026-11-30T06:25:54+01:00
- author: reyna
- via: reyna - claude
- milestone: T-676
- tasks: T-676, T-677, T-678, T-679, T-680, T-682
- approved: 2026-11-30T06:27:36+01:00 by reyna
- valid-from: 2026-11-30T06:27:36+01:00
- history: 2026-11-30T06:25:54+01:00 reyna via reyna - claude: created
- history: 2026-11-30T06:27:36+01:00 reyna via reyna - claude: approved

## Summary

Version 1.8.0 adds the check for confidential names before a commit (D69).
Decided and binding: each person keeps a private list of terms outside every repository (DOSSIER_NAMES_FILE, or names.txt in the dossier folder of the configuration folder); it is never committed.
Built: dossier names-check finds the terms as whole words in the added lines of git diff --cached (zebra-corp, Zebra Corp and zebracorp find Zebracorp; zebracorporation does not), prints path:line: term and exits with 1; --all checks every tracked file; a term may be allowed for some paths; --install-hook writes a pre-commit hook and refuses when one exists; the planner rules name the check.
Found: a find is an error, so --json carries no list of finds; they are in the message, one per line.
Limits: git commit --no-verify skips the hook, a hook belongs to one clone, and history that was pushed is not checked.
Checks: 2816 tests on Windows, 2820 on Linux (WSL) and CI passed.
