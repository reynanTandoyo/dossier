<!-- dossier-format: 1 -->
# FND-018 · Since phase 1.10.0, phase test-changed works in this repository and chooses the

- kind: finding
- status: approved
- created: 2026-12-27T00:46:28+01:00
- author: reyna
- via: reyna - claude
- approved: 2026-12-27T00:46:28+01:00 by reyna
- valid-from: 2026-12-27T00:46:28+01:00
- task: T-738
- topic: todo
- related: DIG-012
- history: 2026-12-27T00:46:28+01:00 reyna via reyna - claude: created
- history: 2026-12-27T00:46:28+01:00 reyna via reyna - claude: approved
- history: 2026-12-27T00:46:36+01:00 reyna via reyna - claude: changed — related DIG-012

## Observation

Since phase 1.10.0, phase test-changed works in this repository and chooses the tests; test_cmd no longer runs the whole suite as DIG-012 says

## Evidence

phase test-changed --all: 203 units, 2,950 tests passed, 3 ignored, as with the old script; --audit: 0 missed; a run without changes takes about 10 s, a change in src/ still selects all 203 units
