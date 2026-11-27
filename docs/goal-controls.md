# Live user goal controls and session tasks

A **goal** is the overall objective, completion criteria, constraints, and
continuation policy. **Session tasks** are individual work items and their
statuses. They share an append-only journal, not a lifecycle: completing all
tasks does not complete the goal, and goal edits/clears do not remove tasks.

## User commands

These commands work while the agent owns the session and is processing:

| Command | Effect |
| --- | --- |
| `/goal show` | Show only the objective, criteria, status, and budget. |
| `/goal inspect` or `/goal why` | Open the TUI goal inspector with evidence history and status controls. |
| `/goal edit` | Open the current goal text in a prefilled multiline editor. |
| `/goal edit <objective>` | Edit the objective; preserve a pending answer review. |
| `/goal override [objective]` | Explicitly dismiss review and reopen the goal, optionally replacing its objective. |
| `/goal budget <positive tokens>` | Change the cap without resetting spent tokens. |
| `/goal budget none` | Explicitly remove the cap. |
| `/goal pause` | Stop goal continuation. |
| `/goal resume` | Resume without bypassing review or an exhausted cap. |
| `/goal done` | Record the human's explicit completion decision. |
| `/goal clear [reason]` | Remove the goal, preserving all tasks. |
| `/tasks [list]` | Show work items, including done/blocked/cancelled tasks. |

In the `/ask` answer-review prompt, type `/` to reach commands without accepting
the answer or granting tool approval. In the text editor, arrows/Home/End move the
cursor, typing/Backspace edits in place, Enter adds a line, and paste supports
multiline text. **Ctrl+S saves; Esc discards.** Opening/typing does not alter or
pause the live goal. Concurrent goal changes retain your draft instead of silently
overwriting them; live token accounting alone does not cause a conflict.

In the TUI, saving a changed goal cancels the old turn and resumes an active goal
with its updated objective after ownership
returns. It cannot undo tools that already ran. Overrides retain token usage;
an exhausted budget stays enforced until you explicitly raise/remove it.

## TUI goal inspector

Open **Settings** (`/settings`), select the first row **Session goal**, and press
**Enter** to inspect the goal and change its status. This also works while the
agent owns the session; **Esc** closes the inspector back to Settings.
Alternatively, press **F8** or enter `/goal inspect`. The panel shows its status,
requirements, budget, answer-review hold, and recorded verification history,
newest first. Use the
arrow keys or Page Up/Down to scroll and **F5** to refresh.

Status changes use the existing human-authorized controller:

| Key | Action (Enter confirms; Esc cancels) |
| --- | --- |
| **r** | Resume, preserving budgets and answer-review holds. |
| **d** | Explain why the blocker is wrong, then press Enter to save the correction and resume. Esc cancels the correction. |
| **p** | Pause goal continuation. |
| **c** | Mark complete by **human override**, not verifier proof. |

Opening, scrolling, refreshing, and closing the inspector do not change the
goal. Confirmations are rejected if the session or viewed goal revision has
changed; refresh before retrying. Resume cannot bypass an exhausted budget or
pending answer review. Pausing cannot undo tools that already ran.

A blocked goal in the current session displays a persistent **Goal blocked**
banner with an **F8** shortcut. The banner does not take keyboard focus and also
appears when opening an already-blocked session. Once the goal leaves blocked
status, the banner clears. Repeated polling does not create repeated alerts.

The correction form accepts typing and pasted text. **Shift+Enter** adds a line.
Feedback is saved in the session as user input before resumption, so the agent
receives the correction without changing the objective or requirements. A busy
session or changed goal retains the draft and does not resume. If a review or
budget prevents resumption after saving feedback, the panel reports that
distinction and retains the correction.

New verification records retain the submitted evidence, labeled as a worker
claim, alongside verifier findings. Older records may contain no evidence or
only a PASS result: the panel reports missing details rather than inventing a
blocker. Historical records are not proof that a blocker still exists.

## Authenticated user/admin API

The existing `GET` and `POST /api/session/{id}/goal` endpoints use the existing
authentication/authorization layers. Read the current `goal.id` and `updatedAt`,
then submit `goalId`, `updatedAt`, and `action`. Editable fields are `objective`,
`successCriteria`, `forbidden`, and `tokenBudget` (JSON `null` removes the cap).
Human actions include `override` and `force_complete`. Override accepts a stale
revision only for the same goal identity; it cannot accidentally edit a replacement
goal. HTTP changes are persisted immediately and read at model/goal boundaries;
they do not revoke a tool operation already in flight.

## Model tools

Model `blocked` requests now require a stable `blocker` description and a
`blocker_kind`. Authorization waits and task-local blockers are refused: keep
the goal active, prepare the requested action, and ask through the available
question/approval tool or an authorized configured push, email, or SMS channel.
Do not send duplicate requests or treat notification delivery as approval.

For eligible external blockers, the runtime requires fresh evidence on three
consecutive goal turns. Same-turn retries and identical evidence do not count;
goal edits, resumes, and review transitions reset the audit. These observations
are not verifier rejections and cannot exhaust the completion rejection cap.
Only then does independent opposition evaluate the saved objective, unfinished
tasks, and recent observations. A bare PASS, an authorization classification,
an open requirement, or an identified workaround cannot authorize `blocked`.
Full passing reports are retained for inspection. Rejected blocked claims keep
the goal active rather than automatically pausing it through the attempt cap.

Use `create_goal`, `get_goal`, `edit_goal`, and verifier-gated `update_goal` for
goals. `session_task` advertises only `task_add`, `task_status`, and tasks-only
`list`. Its old explicit goal action names remain compatibility aliases, not
the advertised task workflow. Model `edit_goal` calls cannot invoke the human
override or force-completion actions, including by bypassing the JSON schema.

Configure verifier selection and inspect harness-owned model identity through the [verifier model API](api/verifier-model.md).
