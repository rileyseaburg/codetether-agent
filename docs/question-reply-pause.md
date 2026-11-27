# Question-dialog explanations pause goal work

Acceptance contract:

- Given an active goal and an open question dialog, when the user asks for an
  explanation instead of choosing an execution scope, retain their exact answer
  and the original question and enter durable answer review.
- Stop remaining tool calls in that response and the current work loop. Generate
  the explanation through the existing tool-free answer path.
- After displaying the explanation, keep it visible and keep goal continuation
  stopped. Only explicit human continuation or acceptance releases the hold.
- Follow-up questions retain the hold. Goal/task status updates cannot release it.
- Ordinary execution choices such as "Plan only" remain ordinary question answers.

Regression example from session f665efb9-6dd0-47c7-bb33-50af83ac1917:
"it wasnt lost i asked you to explain why you need tthat srcipt and wha thcange sit is mamking"
The agent must explain and wait, rather than declare the explanation addressed
and start another task.

## Bounded explanation context

- Side questions copy bounded recent textual context, never the entire loaded
  transcript. The current question remains exact; older context and long tool
  outputs are explicitly identified as omitted or excerpted.
- Reasoning signatures, images and file payloads are excluded. Historical tool
  results are quoted evidence, not unmatched protocol tool results.
- Input is capped at 24,000 UTF-8 bytes, reduced for smaller known model windows,
  with room reserved for output and protocol framing. Oversized questions fail
  locally without truncating the user's request or releasing an answer hold.
- Regression coverage includes 6,000-message histories, Unicode tool output,
  opaque reasoning, exact question preservation and provider-call admission.
