# templates

Template families. Only `icons` implemented (M1). Each file exposes `generate(seed: u64) -> Asset`.

## CONVENTIONS
- Pure function of seed -> Asset; no IO.
- Use crate::rng::Rng for all randomness.
- Variant string drives filename; keep lowercase ASCII with hyphens.
- Keywords must satisfy validator (10..50, lowercase, deduped).
- Title <=70 chars, no comma.

## ANTI-PATTERNS
- No raster/embedded images.
- No text unless template opts in.
- Closed filled paths preferred.