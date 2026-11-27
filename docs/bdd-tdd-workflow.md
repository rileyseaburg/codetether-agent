# Requirements before implementation

CodeTether's shared agent instructions treat software delivery as BDD
(behavior-driven development) followed by TDD (test-driven development).
The workflow applies to normal sessions and delegated agents, including
sessions without a goal. It uses the existing `session_task` journal.

## Acceptance requirements

- Given a software change request, when the agent has inspected enough context
  to understand it, then it defines the complete requested end-to-end behavior
  before changing implementation code.
- Given those requirements, when implementation is about to begin, then each
  independently verifiable behavior is saved as a session task with stable ID,
  Given/When/Then scenarios, scope, assumptions, and a validation plan.
- Given a saved behavior, when the agent implements it, then it first observes
  a relevant failing test, makes it pass, and refactors with tests still passing.
- Given a completed behavior, when its task is marked done, then the evidence
  identifies the scenario, tests, results, and validation limitations.
- Given resumed work or revised requirements, when the agent continues, then
  it uses the persisted tasks and preserves the history of scope changes.
- Given non-software work or unavailable testing infrastructure, then the agent
  uses proportionate verification and records limitations without inventing
  test results or bypassing tool permissions.

## Example task

```json
{
  "action": "task_add",
  "id": "REQ-001",
  "content": "Outcome: a user can save a draft and reopen it. Scope: editor through persistent storage. Given an authenticated user with an edited draft, When they save and reopen it, Then the saved content is restored. Given storage is unavailable, When they save, Then an actionable error is shown and edits are retained. Assumptions: existing authentication rules apply. Validation: integration tests for persistence and failure handling, plus the existing editor end-to-end test."
}
```

Use `task_status` with `in_progress` while working and a `note` to retain
red/green results, test paths, commands, and remaining coverage. Request `done`
only with evidence for all saved scenarios; the existing independent task
review decides whether completion is accepted. Use `parent_id` for subordinate
implementation work. A checklist of files to edit is not a behavior contract.

These are model instructions, not a new runtime prohibition on file writes.
Existing task persistence and completion verification provide the durable
record and completion checks. No goal or budget is created by this workflow.

## Required complementary protection

Task requirements and their event logs must be authoritative artifacts that
the agent cannot rewrite, delete, truncate, or replace through filesystem or
shell tools, including full-access mode. Only task operations may append
validated changes. Original requirements and every status/evidence update
must remain available after completion and across session restarts.

The current same-account JSONL journal does not provide this isolation.
The selected architecture is a dedicated local service account owning the
authoritative task store. Its API must expose validated task operations, never
arbitrary file writes or raw event appends. Completion must retain independent
verification; revisions must retain the original requirement. If the service
is unavailable, mutations must fail closed rather than fall back to a writable
local journal. Any local export is a non-authoritative read-only projection.

Acceptance checks for that service must exercise direct writes, truncation,
replacement, deletion, shell/script access, unauthorized API calls, and
unavailability in full-access mode, alongside successful authorized task
updates, completion verification, restart recovery, and revision history.
The complementary Linux service and installation procedure are described in
[Protected task storage](protected-task-store.md). Protection becomes active
only after installing the separately owned service, migrating journals, and
enabling root-owned client routing; the prompt changes alone do not activate it.

The service account must own both the storage directory and its parent so
agent commands cannot replace or rename the store. Task updates must pass the
same validation and independent completion review as the runtime tools;
exposing unrestricted event appends would bypass those checks. Full-access
execution must not inherit credentials or privilege-escalation capabilities
that permit impersonating the storage service account. Installing a separately
owned directory alone does not satisfy this requirement.
