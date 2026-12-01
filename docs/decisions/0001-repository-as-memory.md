# 0001. Repository is the project memory

- Status: Accepted
- Date: 2026-12-01

## Context
The project runs for a long time and will be worked on by many humans and AI agents across sessions. None of them keep memory between sessions.

## Decision
All plans, progress, decisions, and research live in the repository and are pushed to `origin main` as work happens:
- `docs/ROADMAP.md` holds the milestones and current focus. It is the single source of truth for "what next".
- `docs/PROGRESS.md` is an append-only dated log.
- `docs/decisions/` holds the ADRs.
- `docs/research/` holds the surveys that back the design.
- `AGENTS.md` holds the working protocol.

We work directly on `main` (the branch was renamed from `master` on 2026-12-01) and push after every unit of work.

## Consequences
- Any contributor can resume from a fresh clone.
- Docs must be kept current, and a stale roadmap counts as a bug.
- Without feature branches, every push must leave `main` building and green.
