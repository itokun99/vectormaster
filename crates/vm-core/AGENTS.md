# vm-core

Core library: templates, seeded RNG, validator, resvg preview, metadata CSV, bundle writer.

## STRUCTURE
```
src/
  lib.rs            # module exports
  rng.rs            # ChaCha8 Rng
  templates/
    mod.rs          # Asset, Family, generate dispatch
    icons.rs        # only family implemented (M1)
  validate.rs       # pre-submit checks
  render.rs         # SVG -> JPEG
  metadata.rs       # CSV + text writer
  bundle.rs         # run() orchestration
```

## WHERE TO LOOK
| Task | Location |
|------|----------|
| New family | templates/<name>.rs + register in mod.rs Family enum + generate match |
| Validator | validate.rs check_asset |
| Params/ranges | per-template consts (PALETTES, SHAPES) |

## CONVENTIONS
- generate(family, seed) pure function -> Asset.
- Asset fields: family, variant, svg, title, keywords, category, seed.
- Validator called in bundle::run before write; failure aborts run.
- Keywords: lowercase, 10..50, deduped.

## ANTI-PATTERNS
- Don't add deps without PRD justification.
- Don't break determinism (seeded ChaCha).
- Don't write run dir if exists.

## COMMANDS
- test: `cargo test -p vm-core`
- check: `cargo check -p vm-core`