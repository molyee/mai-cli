# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
### Changed
### Deprecated
### Removed
### Fixed
### Security

## [0.2.0] - 2026-03-12

### Added
- Global and local package installation scopes (like `cargo`)
- `-g/--global` flag for `install`, `remove`, and `update` commands
- `--global` and `--local` flags for `list` command
- Local project storage in `.mai/` directory (project-specific packs)
- XDG directory support for global installations (`~/.config/mai/`, `~/.local/share/mai/`, `~/.cache/mai/`)
- Fallback to `~/.mai/` when XDG directories are unavailable
- Local-first pack resolution (local packs override global)
- `InstallScope` enum (`Global`, `Local`) for pack installation scope
- Pack scope tracking in pack metadata and ID format

### Changed
- Default installation scope is now **local** (project-specific)
- Pack ID format now includes scope: `[scope]/[tool]/[name]@[version]`
- `Registry` now supports dual-path storage (global + local)
- Updated documentation with installation scope concepts and usage

## [0.1.0] - 2026-03-12

### Added
- Initial release of mai-cli
- AI tool switching with `mai use <tool>`
- Pack installation and management (`mai install`, `mai remove`, `mai update`)
- Project manifest support (`mai project init`, `mai project sync`)
- Shell completions for major shells
- Support for skills, commands, and MCP connectors
