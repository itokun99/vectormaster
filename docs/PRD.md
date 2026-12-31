# PRD — VectorMaster

**Status:** Draft v0.2 (M1 implemented: Rust core + icons family + CLI)
**Date:** 2026-12-30
**Owner:** aleph
**Target platform:** Adobe Stock Contributor (vector assets)

---

## 1. Problem

Uploading microstock vector assets to Adobe Stock is manual today: create an
asset, export it, write a title and 25-50 keywords, set a category, upload,
repeat. Volume is limited by human time, and the per-asset metadata work is
the bottleneck as much as the artwork itself.

## 2. Goal

A local tool that generates publish-ready vector assets in batch and packages
them for Adobe Stock upload: native vector file, preview JPEG, and a metadata
CSV. One command turns a category template + a parameter matrix into N
ready-to-upload assets.

**Success criteria (v1):**
- Generate >= 50 unique, valid vector assets per run from one template.
- Every asset passes an automated pre-submit validator before it is written
  to the output bundle.
- Output bundle is directly usable: vector file + preview + `metadata.csv`
  whose filenames match the uploaded files.
- Zero manual per-asset metadata editing for the default configuration.

**Non-goals (v1):**
- Uploading to Adobe Stock via API or browser automation (portal upload stays
  manual; the bundle removes the metadata work).
- AI image generation or raster-to-vector tracing.
- Photorealistic or complex figurative illustration.

## 3. Constraints from Adobe Stock

Researched 2026-12-30. Adobe help pages returned HTTP 403 to automated fetch;
items marked (unverified) come from search snippets and third-party guides and
must be confirmed against the Contributor Portal before relying on them.

| Constraint | Detail |
|---|---|
| Accepted formats | `.ai`, `.eps`, `.svg`. Vectors inside a ZIP are not accepted. |
| Format choice | Ship SVG as the source of truth; EPS export via `rsvg-convert`/`gs` or `magick` optional (v1: SVG only unless a rejection requires EPS). |
| Vector hygiene | Closed paths, no embedded raster, no auto-trace, expanded strokes/effects, labelled layers, clean simple paths. (unverified detail) |
| Preview | Contributor Portal auto-generates preview from the vector; a JPEG preview ~1000px+ is recommended when uploading a zip/partner route. (unverified) |
| Metadata CSV | Header: `Filename,Title,Keywords,Category,Releases`. Filename must match uploaded file including extension. (unverified) |
| Title | Plain text, <= 70 characters, avoid commas/special chars. (unverified) |
| Keywords | <= 50, comma-separated, ordered by relevance. (unverified) |
| Category | Adobe numeric category ID. (unverified) |
| AI content | AI-generated or AI-assisted vectors require disclosure/labelling and follow separate guidelines. Our procedural output is not AI-generated and avoids this path entirely. |
| Originality | No trademarked logos, no recognizable people without releases, no text unless intentional. |

**Design implication:** stick to clean, geometric, procedural vector art —
icons, backgrounds, patterns, badges, abstract shapes — the class of asset a
template engine can produce with high acceptance odds.

## 4. Users and use cases

**Primary user:** the portfolio owner (single operator) running the tool
locally on macOS.

1. **Batch run:** pick a template family + variation settings, run once, get an
   output folder with many unique assets and one CSV.
2. **Review:** flip through preview JPEGs, reject the weak ones, delete them
   from the bundle.
3. **Upload:** drag the surviving vector files into Adobe Stock, upload the
   CSV, submit.
4. **Curate:** add a new template or tweak a palette, rerun, get fresh
   variations without duplicates of prior runs.

## 5. Architecture decision

**Chosen: Rust procedural SVG engine (Option A), consumed by CLI now and web UI later.**

- Each asset is a pure function of `(template, params, seed)` -> SVG string.
- Deterministic: same seed reproduces the same asset; a run log records every
  seed so nothing collides across runs.
- Rust workspace, minimal dependencies, single binary: low memory and startup
  cost versus a Python runtime. Preview rasterized in-process with `resvg`
  (pure Rust, no external binary).
- Output is native vector, so Adobe's auto-trace and AI-disclosure rules never
  apply.
- Prompt-driven flow (F7): a free-text prompt (e.g. a trending Adobe Stock
  keyword) is parsed into `(family, params, palette, metadata)` and fed to the
  same generator. The engine does not paint pixels from text; it selects and
  parameterises a vector template. Optional local LLM/API can fill params later
  without changing the SVG pipeline.

**Rejected: raster AI -> trace pipeline.** Traced vectors are explicitly
discouraged by Adobe, produce jagged/huge paths, and trigger AI labelling.
**Rejected: Python prototype.** User chose Rust for light footprint; web UI is
an upcoming requirement.

### Pipeline

```
trend input | prompt | params matrix
        -> intent resolver (keyword/trend -> family + params)   [vm-core::prompt]
        -> generate SVG (pure Rust, string builder)              [vm-core::templates]
        -> validate (shape/path/style rules, no raster, size)    [vm-core::validate]
        -> rasterize preview via resvg crate                     [vm-core::render]
        -> write asset + preview + metadata row                  [vm-core::bundle]
        -> metadata.csv + manifest.json
```

### Module layout (Rust workspace)

```
Cargo.toml                 # [workspace]
crates/
  vm-core/
    src/
      lib.rs
      rng.rs               # seeded ChaCha RNG + param sampling
      templates/
        mod.rs             # Template trait: render(params) -> Svg, metadata(params)
        icons.rs
        backgrounds.rs
        patterns.rs
        badges.rs
      validate.rs          # pre-submit rule checks
      render.rs            # resvg/usvg -> PNG/JPEG preview bytes
      metadata.rs          # title/keywords/category + CSV writer
      bundle.rs            # output layout + manifest.json
      prompt.rs            # prompt -> TemplateSpec (family + params + palette)
      trends.rs            # Adobe Stock Search API + trend sources -> keyword candidates
  vm-cli/
    src/main.rs            # clap CLI
  vm-web/
    src/main.rs            # axum HTTP + single-page UI (later milestone)
```

Core crate dependencies (deliberately small): `serde`, `serde_json`, `csv`,
`rand`, `rand_chacha`, `resvg`/`usvg`, `tiny-skia` (CPU raster), `sha2`.
CLI adds `clap`; web adds `axum`, `tokio`; trend fetch adds `reqwest` (optional
feature, off by default so offline generation needs no network stack).

### Output bundle

```
out/<run-id>/
  svg/<slug>.svg
  preview/<slug>.jpg
  metadata.csv
  manifest.json      # slug -> seed, family, params (for reproducibility)
```

File naming: `<family>-<variant>-<short-id>.svg`, lowercase, ASCII, unique.

## 6. Functional requirements

### F1. Template families (v1)
Four families, each parameterised for variation:
- **Icons**: line/solid UI icons from a primitive set; vary stroke width,
  corner radius, color, container shape.
- **Backgrounds**: gradient-free geometric compositions, wave/blob layouts,
  layered shapes; vary palette, layout, density.
- **Patterns**: seamless tileable geometric patterns (dots, lines, triangles,
  chevrons); vary repeat, scale, palette.
- **Badges/shapes**: badges, banners, starbursts, ribbons; vary points, color,
  inner shape.

Each template exposes `render(params) -> SVG` and `keywords(params) -> list[str]`
plus `title(params) -> str`.

### F2. Seeded variation
- One run seed; per-asset seed derived deterministically.
- Per-family parameter ranges are data (dict), so new palettes or layouts are
  config, not code changes.
- Duplicate guard: hash the generated SVG, skip any asset whose hash already
  exists in the manifest of the current or prior runs.

### F3. Pre-submit validator
Reject an asset before writing if any check fails:
- No `<image>`, `<foreignObject>`, `<script>`, external `href`.
- All paths closed where filled; no zero-length paths.
- `viewBox` present, canvas at least 1000x1000 or 4:3/16:9 preset >= 1000px.
- No text unless the template explicitly opts in.
- File size under a configurable ceiling.
- Has >= 1 shape and >= 1 fill/stroke.
- Metadata: title <= 70 chars with no comma; 10..50 keywords, no duplicates,
  all lowercase.

### F4. Metadata generation
- Title from template + sampled descriptors, <= 70 chars, comma-free.
- Keywords from family base list + param-derived keywords, deduped, ordered
  by relevance, 10..50 total.
- Category ID from a per-family mapping.
- `metadata.csv` written with the exact 5-column header, rows in ASCII, quoted
  where needed.

### F5. Bundle + manifest
- Write all outputs under `out/<run-id>/`.
- `manifest.json` records run seed, per-asset slug, seed, family, params, svg
  sha256. Used for reproducibility and duplicate checks across runs.

### F6. CLI
- `vm generate --family <name|all> --count N [--seed S] [--out DIR]`
- `vm generate --prompt "<trend keyword or description>" [--count N]`
- `vm validate <file-or-dir>` — run the validator standalone.
- `vm manifest --list` — show runs and counts.
- `vm trends <keyword>` — inspect trend signal + candidate families (optional, network feature).

### F7. Prompt / trend-driven generation
- Input: one line of natural language, e.g. `"ramadan lantern background"` or
  `"what is trending now"`.
- `prompt.rs` resolves intent deterministically: keyword hit against family
  vocabularies (synonyms table) -> selects template family + palette + param
  ranges; unknown prompt falls back to scoring keyword overlap across families
  and reports the best match with a reason.
- `trends.rs` (optional, feature-gated): query Adobe Stock Search API
  `/Media/1/Search/Files` with `search_parameters[order]=popularity` (API key
  required) to rank candidate keywords; a manual keyword file is accepted when
  offline. No public search-volume endpoint exists, so trend signal is a
  proxy (result counts, popularity order), not true download revenue.
- Output: N SVG variants + previews + metadata for the resolved intent, same
  bundle as F6.
- Ceiling: no arbitrary text-to-vector painting in v1; prompt selects and
  parameterises templates. Optional LLM fills `TemplateSpec` params in a later
  milestone and must not emit traced rasters (Adobe AI/trace rules).

### F8. Web UI (later milestone)
- Single-page form: prompt input, count, preview grid, download SVG / CSV.
- `axum` server in `vm-web`, calls `vm-core` directly (no shelling out).
- Stateless per request except output bundle written to a run dir.

## 7. Non-functional requirements

- **Platform:** Rust 1.98+ (installed: 1.98.1), macOS arm64 primary, portable
  to Linux/Windows. Single release binary.
- **Footprint:** `vm generate` RSS target < 50 MB; web server idle < 100 MB.
  No Python runtime, no Node.
- **Performance:** 50 assets with previews under 5 seconds on an M2.
- **Dependencies:** Rust crates listed in section 5; trend network stack behind
  an optional feature flag. No system external binaries required for v1.
- **Determinism:** same seed + same version -> byte-identical SVG.
- **Safety:** never overwrites an existing run directory; output paths stay
  inside the run directory.

## 8. Risks and mitigations

| Risk | Mitigation |
|---|---|
| Adobe rejects due to path/gradient/stroke rules | Validator encodes known rules; keep output geometric and flat. |
| Sparse keyword sets hurt discoverability | Per-family keyword banks, keyword count target 25+. |
| Duplicate/similar assets look spammy | Seeded variation + hash duplicate guard; cap assets per template per run. |
| CSV spec wrong (couldn't read Adobe page) | Confirm on first real upload; CSV module isolated so the header/limits are one edit. |
| Prompt selects wrong family or looks generic | Keyword synonym table + explicit resolved-intent echo in CLI/web; user can override family. |
| Trend data is a proxy, not revenue | Label signal source (popularity order, result counts); manual keyword file supported. |
| Rust crate compile friction (resvg/tiny-skia) | Keep core dependency list small; isolate resvg behind `preview` feature if needed. |
| Trademark / text issues | No brand-like shapes, no text by default. |

## 9. Milestones

1. **M0 — Rust workspace skeleton:** `vm-core` + `vm-cli`, `Cargo.toml`,
   rng, validator stub, CSV writer, resvg preview. Builds and runs.
2. **M1 — First family (icons):** template + validator + metadata + preview.
   Target: 50 valid icons + CSV in one run.
3. **M2 — Remaining three families:** backgrounds, patterns, badges.
4. **M3 — Manifest + duplicate guard + multi-run workflow.**
5. **M4 — Prompt resolver (`vm generate --prompt ...`):** keyword vocab,
   family selection, metadata from prompt.
6. **M5 — Trend signal (`vm trends`, Adobe Stock Search API, optional flag).**
7. **M6 — Web UI (`vm-web`, axum):** prompt box -> preview grid -> download.
8. **M7 — EPS export (optional) + real upload verification** against the
   Contributor Portal; correct CSV/spec details from actual feedback.

## 10. Open questions

1. Which family sells best in your current portfolio? Order M1 by that instead
   of icons-first.
2. Is EPS required by buyers in your categories, or is SVG sufficient?
3. One shared palette per run, or per-asset random palette within a curated
   set? (Default: curated set of 8 palettes, sampled per asset.)
4. Do you have an Adobe Stock API key (Adobe Developer Console) for the trend
   endpoint, or should trend input be a manual keyword file first?
5. For the prompt flow, acceptable that v1 maps prompt -> template family +
   params (not arbitrary freeform artwork)?
