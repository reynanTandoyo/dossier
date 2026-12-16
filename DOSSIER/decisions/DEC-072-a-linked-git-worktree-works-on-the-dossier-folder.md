<!-- dossier-format: 1 -->
# DEC-072 · A linked git worktree works on the DOSSIER folder of the main checkout: from ins

- kind: decision
- status: approved
- created: 2026-12-16T10:01:01+01:00
- author: reyna
- via: reyna - claude
- approved: 2026-12-16T10:01:01+01:00 by reyna
- valid-from: 2026-12-16T10:01:01+01:00
- tags: worktree,git,ids
- topic: files
- code: src/worktree.rs, src/find.rs
- history: 2026-12-16T10:01:01+01:00 reyna via reyna - claude: created
- history: 2026-12-16T10:01:01+01:00 reyna via reyna - claude: approved

## Decision

A linked git worktree works on the DOSSIER folder of the main checkout: from inside one, dossier finds the dossier of the main checkout as todo finds TODO.md, so IDs, the write lock and the journal are in one place; where names the worktree, --dossier is never redirected, and a path typed in the worktree is stored as a path of the main checkout.

## Reason

Three workers in three worktrees wrote FND-103 twice and INV-003 into copies that never reached the main branch, and the coordinator wrote another FND-103 (issue #4).
