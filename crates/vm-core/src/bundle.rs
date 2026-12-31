use std::collections::HashSet;
use std::fs;
use std::path::Path;

use sha2::{Digest, Sha256};

use crate::metadata;
use crate::render;
use crate::templates::{self, Asset, Family};
use crate::validate;

pub struct RunOptions {
    pub family: Family,
    pub count: usize,
    pub seed: u64,
    pub out_dir: std::path::PathBuf,
    pub preview_width: u32,
}

pub struct RunResult {
    pub written: usize,
    pub skipped_duplicates: usize,
    pub run_dir: std::path::PathBuf,
}

pub fn run(opts: &RunOptions) -> Result<RunResult, String> {
    let run_dir = opts.out_dir.join(format!("{}-{}-{}", opts.family.as_str(), opts.count, opts.seed));
    if run_dir.exists() {
        return Err(format!("run directory exists: {}", run_dir.display()));
    }
    fs::create_dir_all(run_dir.join("svg")).map_err(|e| e.to_string())?;
    fs::create_dir_all(run_dir.join("preview")).map_err(|e| e.to_string())?;

    let mut assets = Vec::with_capacity(opts.count);
    let mut hashes = HashSet::new();
    let mut skipped = 0;

    let mut attempt = 0u64;
    while assets.len() < opts.count {
        attempt += 1;
        let seed = opts.seed.wrapping_mul(1_000_003).wrapping_add(attempt);
        let asset = templates::generate(opts.family, seed);
        let digest = hex(&Sha256::digest(asset.svg.as_bytes()));
        if !hashes.insert(digest.clone()) {
            skipped += 1;
            continue;
        }
        let report = validate::check_asset(&asset);
        if !report.ok() {
            return Err(format!("asset {seed} failed validation: {:?}", report.errors));
        }
        let file_stem = format!("{}-{}-{seed}", asset.family, asset.variant);
        let svg_path = run_dir.join("svg").join(format!("{file_stem}.svg"));
        metadata::write_text(&svg_path, &asset.svg)?;

        let jpeg = render::svg_to_jpeg(&asset.svg, opts.preview_width, 85)?;
        let preview_path = run_dir.join("preview").join(format!("{file_stem}.jpg"));
        fs::write(&preview_path, jpeg).map_err(|e| e.to_string())?;

        assets.push(asset);
    }

    let pool = assets.clone();
    let rows: Vec<(String, &Asset)> = pool
        .iter()
        .map(|a| (format!("{}-{}-{}.svg", a.family, a.variant, a.seed), a))
        .collect();
    metadata::write_csv(&run_dir.join("metadata.csv"), &rows)?;
    let manifest: Vec<_> = assets
        .iter()
        .map(|a| {
            serde_json::json!({
                "seed": a.seed,
                "family": a.family,
                "variant": a.variant,
                "sha256": hex(&Sha256::digest(a.svg.as_bytes())),
            })
        })
        .collect();
    metadata::write_text(
        &run_dir.join("manifest.json"),
        &serde_json::to_string_pretty(&manifest).map_err(|e| e.to_string())?,
    )?;

    Ok(RunResult {
        written: assets.len(),
        skipped_duplicates: skipped,
        run_dir,
    })
}

pub fn validate_dir(path: &Path) -> Result<(usize, Vec<String>), String> {
    let mut count = 0;
    let mut failures = Vec::new();
    for entry in fs::read_dir(path).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let p = entry.path();
        if p.extension().and_then(|e| e.to_str()) == Some("svg") {
            count += 1;
            let svg = fs::read_to_string(&p).map_err(|e| e.to_string())?;
            if !svg.contains("viewBox=\"") {
                failures.push(format!("{}: missing viewBox", p.display()));
            }
        }
    }
    Ok((count, failures))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
