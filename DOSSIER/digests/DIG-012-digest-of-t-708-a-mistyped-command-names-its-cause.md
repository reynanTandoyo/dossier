<!-- dossier-format: 1 -->
# DIG-012 · Digest of T-708: A mistyped command names its cause in one line (issue #5)

- kind: digest
- status: approved
- created: 2026-12-25T10:22:55+01:00
- author: reyna
- via: reyna - claude
- milestone: T-708
- tasks: T-708, T-709, T-710, T-711, T-712, T-713
- approved: 2026-12-25T10:24:25+01:00 by reyna
- valid-from: 2026-12-25T10:24:25+01:00
- related: FND-018
- history: 2026-12-25T10:22:55+01:00 reyna via reyna - claude: created
- history: 2026-12-25T10:24:25+01:00 reyna via reyna - claude: approved
- history: 2026-12-27T00:46:36+01:00 reyna via reyna - claude: changed — related FND-018

## Summary

Issue 5 is fixed on main; no version with the fix is released yet.
Built: a command line that cannot be read gives one line with the cause, a similar name, the usage and the help command (R-OUT-8, src/usage.rs); with --json it is the JSON error object, which was missing before; a batch names the missing option, which it did not.
Found: the parser prints the cause first and a general hint last, so a reader of the last line (tail -1) saw only the hint; the first live check searched the whole output and therefore passed while the bug was there.
Built: phase is set up for this project (phase.toml, the guard hooks, scripts/test.sh, scripts/live-check.sh).
Found: phase test-changed 1.1.0 starts the test programs without CARGO_BIN_EXE_dossier, so 109 of 199 test units failed; test_cmd therefore runs the whole suite.
Found: the live-check log of phase 1.1.0 is opened for appending only and the bash of Git cannot write to it (FND-015); the script then writes to target/live-check.log.
Open: phase land pushes main when it has an upstream, against the rule that the owner decides when to push; the tasks were done without workers for that reason.
Checks: 2908 tests on Windows passed, and the live check passes with the new build and fails with 1.10.0; Linux and CI were not run.
