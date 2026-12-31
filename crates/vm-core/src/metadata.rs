use std::fs::File;
use std::io::Write;
use std::path::Path;

use crate::templates::Asset;

pub const CSV_HEADER: [&str; 5] = ["Filename", "Title", "Keywords", "Category", "Releases"];

pub fn write_csv(path: &Path, rows: &[(String, &Asset)]) -> Result<(), String> {
    let mut wtr = csv::Writer::from_path(path).map_err(|e| e.to_string())?;
    wtr.write_record(CSV_HEADER).map_err(|e| e.to_string())?;
    for (filename, asset) in rows {
        wtr.write_record([
            filename.as_str(),
            asset.title.as_str(),
            &asset.keywords.join(", "),
            &asset.category.to_string(),
            "",
        ])
        .map_err(|e| e.to_string())?;
    }
    wtr.flush().map_err(|e| e.to_string())?;
    Ok(())
}

pub fn write_text(path: &Path, text: &str) -> Result<(), String> {
    let mut f = File::create(path).map_err(|e| e.to_string())?;
    f.write_all(text.as_bytes()).map_err(|e| e.to_string())
}
