# PROJECT KNOWLEDGE BASE

**Generated:** 2026-12-30
**Commit:** (working tree)
**Branch:** main

## OVERVIEW
VectorMaster: Rust workspace generating publish-ready SVG vector assets for Adobe Stock. Procedural template engine (icons family implemented) + validator + resvg preview rasterizer + metadata CSV bundle. CLI `vm` only; web UI planned.

## STRUCTURE
```
vectormaster/
├── crates/
│   ├── vm-core/    # library: templates, rng, validate, render, metadata, bundle
│   └── vm-cli/     # clap binary consuming vm-core
├── docs/PRD.md     # full spec
├── Cargo.toml      # workspace
└── AGENTS.md
```

## WHERE TO LOOK
| Task | Location | Notes |
|------|----------|-------|
| Add template family | crates/vm-core/src/templates/ | impl Template-shaped fn generate(seed)->Asset; register in templates/mod.rs + Family enum |
| Validation rules | crates/vm-core/src/validate.rs | check_asset |
| Preview raster | crates/vm-core/src/render.rs | usvg + resvg + jpeg_encoder |
| Output bundle/CSV | crates/vm-core/src/bundle.rs, metadata.rs | run() writes svg/preview/csv/manifest |
| CLI args | crates/vm-cli/src/main.rs | clap |

## CODE MAP
- vm-core::templates::Asset / Family / generate
- vm-core::validate::check_asset -> Report
- vm-core::bundle::run -> RunResult
- vm-core::rng::Rng (ChaCha8)

## CONVENTIONS
- Workspace resolver 2; edition 2021; release profile size-optimized.
- Minimal deps; no external binaries for v1.
- Deterministic seeded generation; duplicate guard by SVG sha256.
- Each family exposes generate(seed)->Asset with title/keywords/category.

## ANTI-PATTERNS
- Never overwrite existing run dir (bundle::run errors if exists).
- No raster/embedded images in SVG (validator forbids).
- No text unless template opts in.

## COMMANDS
- build: `cargo build`
- run: `cargo run -p vm-cli -- generate --family icons --count 50 --seed 42`
- validate: `cargo run -p vm-cli -- validate <path>`
- test: `cargo test` (none yet)