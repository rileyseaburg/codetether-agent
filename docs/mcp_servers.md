# Persistent MCP servers

Define named **stdio** MCP servers in `codetether.toml` or `.codetether/config.toml`
at the workspace root. The user-level CodeTether `config.toml` supports the same section.

## Configuration

```toml
[mcp.servers.files]
command = "npx"
args = ["-y", "@modelcontextprotocol/server-filesystem", "/path/to/allowed directory"]
enabled = true
```

`command` is one executable, not a shell command. `args` is a literal argument
array: spaces inside an entry are preserved. `args` defaults to `[]`; `enabled` to `true`.

Project definitions are ignored until a user trusts the workspace after review:

```sh
codetether config project status
codetether config project trust
```

## Agent use

```json
{"action":"list_servers"}
```

```json
{"action":"call_tool","server":"files","tool_name":"list_allowed_directories","arguments":{}}
```

Send these to the `mcp` tool (`mcp_bridge` alias). `list_tools`, `list_resources`,
and `read_resource` also accept `server`. Use either `server` or `command`, not both.

## CLI and TUI

```sh
codetether mcp list-servers --json
codetether mcp list-tools --server-name files --json
codetether mcp call --server-name files --tool list_allowed_directories --arguments '{}'
```

```text
/mcp configured
/mcp connect files
/mcp tools files
```

## Reloading and security

Agents can edit these TOML files through normal approved file-edit tools. The next
named bridge/CLI invocation reloads the file; no application restart is required.
TUI connections are snapshots: repeat `/mcp connect files` to reconnect after edits.
Reading/listing definitions never starts processes. Connecting still requires normal
subprocess approval; a saved name does not grant execution permission.
Trusted project entries replace same-named global entries as whole definitions.
Use `enabled = false` to disable an inherited entry; include its `command` field.
HTTP/SSE servers and per-server environment overrides are not supported here. Do not
commit credentials; use inherited environment variables or a secure launcher instead.
