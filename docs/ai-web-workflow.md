# AI Collaboration Workflow (Web)

This document defines the handoff process for browser-based AI sessions. It is not an AI system instruction.

## Roles
- Product Owner (human): approves scope, ADRs, merge and release.
- ChatGPT: architecture/product controller; specifies work and independently reviews contracts.
- Grok: implementation agent; proposes patches and reports test evidence.
- Claude: independent reviewer; audits diffs, security and regression.

## Per-task loop
1. Product Owner selects a bounded task and approved ADRs.
2. Controller sends the task template and exact repository/branch context.
3. Implementation AI returns a patch or commit-ready file set, test results and limitations.
4. Product Owner applies changes through GitHub web UI or an approved workflow.
5. Reviewer examines the actual diff, not only the implementation summary.
6. Controller checks architectural impact and acceptance criteria.
7. Human merges only after CI is green and review findings are resolved.

## Browser-session constraints
AI sessions do not automatically share state or repository access. Paste the relevant files, diff, workflow result or PR URL into each session. Never claim a commit, test or deployment occurred unless the corresponding GitHub evidence is present.

## Task size
One task should normally change one cohesive domain slice. Avoid asking an AI to implement multiple unrelated services in a single prompt.

## Required handoff
- Changed files / patch
- Requirement and acceptance criteria
- Commands run and actual outcomes
- Migration and security impact
- Failure/recovery behavior
- Known gaps and next task
