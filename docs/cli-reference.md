# CLI Reference

## Commands

### `mai use <tool>`
Switch active AI tool.

```bash
mai use claude
```

**Tools**: `claude`, `cursor`, `windsurf`

---

### `mai install <pack>[@version]`
Install a pack.

```bash
mai install my-pack
mai install my-pack@1.2.3
mai install my-pack --description "Desc" --source "https://..."
```

**Version formats**: `latest`, `1.2.3`, `^1.2.3`, `~1.2.3`, `>=1.0.0, <2.0.0`

---

### `mai list [tool]`
List installed packs.

```bash
mai list
mai list claude
```

---

### `mai remove <pack>`
Remove a pack.

```bash
mai remove my-pack
```

---

### `mai update <pack>`
Update a pack.

```bash
mai update my-pack
```

---

### `mai project init`
Initialize project.

```bash
mai project init
```

---

### `mai project sync`
Generate lock file.

```bash
mai project sync
```

---

### `mai project check`
Verify lock integrity.

```bash
mai project check
```

---

### `mai completions <shell>`
Generate shell completions.

```bash
mai completions bash > ~/.local/share/bash-completion/completions/mai
mai completions zsh > ~/.zfunc/_mai
mai completions fish > ~/.config/fish/completions/mai.fish
```

**Shells**: `bash`, `zsh`, `fish`
