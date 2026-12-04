# cash-fllow Development Cycle

This document defines a one-week, daily-commit development cycle for the cash-fllow repositories: backend, contract, frontend and mobile. It is the shared operating plan for the week.

## Principles

- One commit per repository per day, landing on `main`.
- Conventional commit messages using the prefix assigned to each day.
- Every commit leaves CI green and documentation accurate.
- Small, reviewable changes are preferred over large unreviewable ones.

## Week at a glance

| Day | Theme | Commit prefix | Outcome |
| --- | --- | --- | --- |
| 1 | Baseline and planning | `docs:` | Cycle documented and known defects recorded |
| 2 | CI and configuration | `ci:` / `chore:` | Workflows and scripts runnable in every repository |
| 3 | Test coverage | `test:` | Gaps closed in the highest-risk modules |
| 4 | Focused fixes | `fix:` / `feat:` | Baseline defects resolved |
| 5 | Security and dependencies | `security:` | Audits clean and secret hygiene verified |
| 6 | Developer experience | `docs:` / `refactor:` | Documentation and local setup consistent |
| 7 | Release readiness | `release:` | Changelog, version and final verification |

## Definition of done

- CI passes for the commit in every affected repository.
- No secrets, generated artifacts or stale brand names are committed.
- Documentation links resolve and match the code.
- The commit message follows the prefix assigned to the day.

## Resuming the cycle

Say `cash-fllow Day N` to execute the next day's backlog. Each day produces one commit per repository; days are not skipped.

## Baseline scan

The baseline scan found four concrete defects that feed the daily backlog:

- Backend: five `mutation:*` scripts point at modules that do not exist in the tree.
- Contract: the README linked to a fee document whose filename differs. Fixed in the Day 1 commit.
- Frontend: the Storybook config and workflow reference six packages absent from `package.json`.
- Mobile: the repository has no CI workflow yet.

No TODO, FIXME or unimplemented markers were found in the current source tree.

## This repository's backlog

| Day | Task | Status |
| --- | --- | --- |
| 2 | Verify the module-reachability and error-code parity scripts after the crate rename. | Completed in PR (scripts made path-independent; CI checks added). |
| 3 | Add regression tests for fee calculation and dispute resolution paths. | Completed in PR (`test_regressions.rs`). |
| 4 | Finish the README link correction started in Day 1 and verify every documentation link. | Completed in PR (docs link checker + fixed stale doc/link drift). |
| 5 | Run `cargo audit` and confirm all contract metadata URLs resolve. | Completed in PR (audit run documented; metadata URLs/icon verified). |
| 6 | Update `contracts/README.md` and the deployment guide for the renamed crate. | Completed in PR (crate/path naming and build instructions aligned). |
| 7 | Build optimized WASM and record artifact sizes in the changelog. | Completed in PR (`CHANGELOG.md` records artifact sizes). |
