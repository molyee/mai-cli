# Getting Started

## Install

```bash
cargo install --path .
```

## Quick Start

**1. Switch AI tool**
```bash
mai use claude
mai use cursor
mai use windsurf
```

**2. Install pack**
```bash
mai install my-pack              # Latest
mai install my-pack@1.2.3        # Specific version
mai install "my-pack@>=1.0.0, <2.0.0"  # Range
```

**3. List packs**
```bash
mai list                 # All packs
mai list claude          # Tool-specific
```

**4. Project management**
```bash
mai project init         # Create mai.toml
mai project sync         # Generate mai.lock
mai project check        # Verify integrity
```

## Next Steps

- [CLI Reference](cli-reference.md)
- [Project Config](project-config.md)
- [Versioning](versioning.md)
