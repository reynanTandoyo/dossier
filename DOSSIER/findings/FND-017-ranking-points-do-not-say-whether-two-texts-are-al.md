<!-- dossier-format: 1 -->
# FND-017 · Ranking points do not say whether two texts are alike

- kind: finding
- status: approved
- created: 2026-12-26T09:32:41+01:00
- author: reyna
- via: reyna - claude
- approved: 2026-12-26T09:32:41+01:00 by reyna
- valid-from: 2026-12-26T09:32:41+01:00
- task: T-729
- tags: ranking,dead-end,ruled-out
- topic: search
- code: src/select.rs::alike, src/ruled.rs
- history: 2026-12-26T09:32:41+01:00 reyna via reyna - claude: created
- history: 2026-12-26T09:32:41+01:00 reyna via reyna - claude: approved

## Observation

A limit on the ranking points is no measure of likeness: a title word gives five points, so one accidental title word reached a third of the weight of eight words. Whether a dead end fits is therefore decided by the words both texts share (R-RULED-4), and the points only order what fits.

## Evidence

The first version of T-729 passed lint and its own unit tests; the test with the airports decision of issue #9 failed on it
