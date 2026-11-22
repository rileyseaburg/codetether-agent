# Worktree reconciliation — 2026-11-22

Forgejo main is authoritative. Historical worktree source was committed before reconciliation; no worktrees were deleted. Generated outputs, dependency symlinks, and local repair scripts were not imported.

## Historical source snapshots

These drafts describe features already present in the current source. Their snapshot commits are retained in main ancestry while the newer implementations remain in place.

| Worktree | Snapshot | Resolution |
| --- | --- | --- |
| `child-09b63f12d58449a897bf7a0930d51d59` | `6c364b9d43` | Monarch OAuth is integrated and split into modules; retain upstream refresh and scope validation (1dc67653a). |
| `child-a4e425e9df9a46579c8961c66779cfb7` | `e68a02a13a` | Gemini image transport is integrated with authenticate/recovery improvements (efa590feb). |
| `child-a52d4e66388249ffa5cbf65de9571aa2` | `e42c4dc879` | RustyRoad and shell guards were integrated (c4dbfea6f) and extracted into native/tool crates (ac8466408, e745cf70b). |
| `child-a5ddc0fcdae44f259734a78aa5ad6341` | `5adf97dc03` | The standalone MCP protocol draft is superseded by shared codetether-mcp-core wire contracts (b2a26923e); retain the current crate graph. |
| `child-ac244b41739143449896153854baef11` | `c19cb6c28b` | Rust build tooling is integrated with guarded cache-build/cache-publish actions (932a971ca); retain those additions. |
| `child-bc89180a82334294bff4bb6cf67e3f16` | `7a4638933c` | LM Studio budgeting is integrated with resumable generation and queueing (1ac440757), plus Groq handling (1dc67653a). |
| `child-f192c0596e0449ae97c34dfcbe736487` | `4b4ad18f20` | Both schema lifecycle scenarios already exist in schema_lifecycle.rs (9ea051814); do not duplicate the recreated-directory test. |
| `child-f6b35057ee674aaa814272924f707336` | `8438aff58a` | Title tests are already integrated; retain module-level test placement instead of the draft nested module (ce745b37d). |

## Other resolutions

Committed worktree branches were merged with newer mainline fixes retained: JSON parse error context, final-text handling of reasoning responses, the extracted provider-core crate graph, and current workspace-root behavior. The delegated-goal state/control changes were incorporated and the malformed extra closing braces in its assignment type were removed.

The configured MCP server work already present in the main checkout was committed before merging the matching child branch.

## Validation

Focused Rust package tests and doc tests: 260 passed, 0 failed, 8 ignored. Packages: codetether-config, codetether-mcp-core, codetether-native-mcp-client, codetether-session-title, codetether-gemini-web-protocol, codetether-rust-build, and codetether-rust-repair.

Delegated-goal checks additionally passed 37 unit tests, 1 integration test, and 20 doc tests. Formatting checks passed for all 12 changed crates. Focused Clippy checks passed with existing warnings. Full-repository formatting reports a pre-existing difference in provider-factory dispatch_gemini_cli.rs.
