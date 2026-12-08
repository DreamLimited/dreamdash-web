# Claude guidance

_Last verified: 2026-12-06._

Dream Dash web is the public marketing site for the Dream Dash product at dreamdash.org.
It is owned by United Dream Limited (DreamLimited); the authenticated app is in DreamLimited/dreamdash-app.

@AGENTS.md

## Commands

- Local preview: `python3 -m http.server 8000`
- Missing-ref gate, as CI runs it: `bash scripts/check-new-missing-refs.sh <base-sha>`
- Full missing-ref listing: `node scripts/check-local-refs.mjs .`
- Icon subset, after a page uses a new bx icon: `python3 scripts/subset-boxicons.py` (needs fonttools and brotli)
- Retained-page enrichment: `node tools/enrich-site.mjs` (no arguments; rewrites marked blocks in place)

There is no build step. Nothing is built locally.

## Pipeline

`.gitlab-ci.yml` is a single job, `check:local-refs` (node:26.7.0-trixie). It runs on merge request events and on the default branch. It does not include launch-sequence.

## Deploy

GitHub Pages publishes the root of `main`. There is no Argo CD application.

## Traps

- `check-local-refs.mjs` exits 1 on `main` because of old theme leftovers. CI fails only on new missing refs.
- Anything merged to `main` is public at dreamdash.org, including this file.
- `tools/enrich-site.mjs` rewrites the retained pages; re-run it after structural changes to them.

## Policy

- No ADRs in this repo. Repo rules are in AGENTS.md.
- Fleet standards: `~/.claude/CLAUDE.md`.
