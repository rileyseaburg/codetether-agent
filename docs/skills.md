# Local agent skills

Ask CodeTether to **list available skills**, **find skills for reviewing a pull request**, or **use $check-pr to review this diff**. The model receives a short catalog and can load a matching skill through the read-only `skill` tool. Selection is model-driven. The same skills work across model providers.

## Create a skill

Save this as `.github/skills/check-pr/SKILL.md` in a project or `~/.codetether/skills/check-pr/SKILL.md` for personal use.

```markdown
---
name: check-pr
description: Review pull requests for missing tests and compatibility risks.
---

Read the diff. For each changed behavior, identify the test that covers it.
Report uncovered behavior with the file and line number.
```

The optional YAML header supplies the name and description. Without a name, CodeTether uses the parent directory of `SKILL.md` or the filename stem of a flat `.md` file. Set `disable-model-invocation: true` to omit a skill from automatic suggestions and mark it manual in search results. This flag guides model selection. It does not impose an access restriction.

## Discovery order

The first valid match for a case-sensitive name wins. Session, swarm and A2A worker tools start in their assigned directory and search upward through the closest Git root. Outside Git they search only the assigned directory before personal locations.

1. At each project level CodeTether looks in `.codetether/skills`, `.github/skills`, `.agents/skills`, `.claude/skills`, `.copilot/skills`, `.codex/skills`, `.gemini/skills`, `.cursor/skills` and [other provider directories](../crates/codetether-skill-tool/src/roots/providers.rs).
2. Personal lookup starts with `~/.codetether/skills`, `~/.copilot/skills`, `~/.agents/skills`, `~/.claude/skills` and `~/.github/skills`. It also checks the remaining provider paths under your home directory, plus `~/.config/{codetether,opencode,goose,amp,agents}/skills`, `~/.codeium/windsurf/skills` and `~/.gemini/antigravity/skills`. The tool respects `COPILOT_HOME`, `CODEX_HOME`, `CLAUDE_CONFIG_DIR` and `XDG_CONFIG_HOME`.
3. Add skill directories with `CODETETHER_SKILLS_DIRS` (separate paths with `:` on Unix or `;` on Windows) or [Copilot's `COPILOT_SKILLS_DIRS`](https://docs.github.com/en/copilot/reference/copilot-cli-reference/cli-command-reference) (comma-separated). Relative paths start at the assigned directory. Unix also checks `/etc/codex/skills` last.

Within a location, nested `SKILL.md` packages take precedence over flat Markdown files at the top level. Other Markdown files inside a package remain supporting material. Project roots must resolve directly and the scanner skips symlinked entries. For a shared skill library, configure its actual directory as an extra location.

## Inspect or load a skill

The tool accepts these JSON arguments.

```json
{"action":"list","query":"review"}
```

Omit `query` for all skills. Search matches names and descriptions case-insensitively. Each result shows the selected file path.

```json
{"action":"load","skill_name":"check-pr"}
```

Loading returns the Markdown body and source path. Resolve relative references against the source file's directory. The tool never runs bundled scripts or expands shell commands. Normal tool permissions still apply.

Both actions rescan disk. The model's initial catalog is a snapshot of at most 4 KiB per registry. Discovery examines up to 4,096 entries and eight levels per location, skips files above 256 KiB and ignores malformed or unterminated YAML headers. Headers must fit in 16 KiB. Tool output uses the normal CodeTether output budget.
