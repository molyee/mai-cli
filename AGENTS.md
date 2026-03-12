# AGENTS.md

**mai** — AI tooling package manager. Rust CLI (edition 2024).

## Quick Context

| Purpose | Manage skills/commands/MCPs for AI tools (Qwen, Claude, etc.) |
|---------|---------------------------------------------------------------|
| Entry | `src/main.rs` → `cli::Cli` (clap) |
| Core | `src/core/` — pure domain logic (no I/O) |
| Storage | `src/storage/` — XDG paths, registry, lockfile |
| Config | `~/.config/mai/`, `~/.local/share/mai/` |

## Module Boundaries

```
cli/       → core + storage + manifest  (orchestrates)
core/      → nothing                     (pure types)
storage/   → core                        (file I/O)
```

## Key Types

```rust
Pack { name, pack_type: PackType, version: Version, tool, metadata }
Version { major, minor, patch }
MaiConfig { active_tool, tools: HashMap<String, ToolConfig> }
ProjectManifest { project: ProjectInfo, dependencies: Vec<DependencySpec> }
LockFile { version, packs: HashMap<String, Vec<LockedDependency>> }
```

## Commands

| Command | File | Purpose |
|---------|------|---------|
| `mai use` | `cli/use_cmd.rs` | Switch active AI tool |
| `mai install` | `cli/install_cmd.rs` | Install pack |
| `mai list` | `cli/list_cmd.rs` | List packs |
| `mai project` | `cli/project_cmd.rs` | Init/sync project |
| `mai remove` | `cli/remove_cmd.rs` | Remove pack |
| `mai update` | `cli/update_cmd.rs` | Update pack |
| `mai completions` | `cli/completions_cmd.rs` | Shell completions |

## Files to Read First

1. `TODO.md` — current phase, next actions
2. `.ai-factory/AI_OPTIMIZATION_PLAN.md` — optimization goals
3. `src/core/pack.rs` — domain types
4. `src/storage/xdg.rs` — path handling

## Conventions

- **Naming**: `snake_case` vars, `PascalCase` types
- **Errors**: `anyhow::Result` app, custom enums domain
- **Comments**: Only "why", not "what"
- **Tests**: One per function, minimal setup
- **Files**: Max 500 lines

## Build & Test

```bash
cargo build
cargo test
cargo clippy -- -D warnings
```

## XDG Paths

| Dir | Path |
|-----|------|
| Config | `~/.config/mai/config.toml` |
| Data | `~/.local/share/mai/` |
| Cache | `~/.cache/mai/` |

## Project Files

| File | Purpose |
|------|---------|
| `mai.toml` | Project manifest (dependencies) |
| `mai.lock` | Pinned versions + hashes |

---
*Keep this file updated. Token-efficient. No verbosity.*
