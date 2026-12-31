use crate::templates::Asset;

#[derive(Debug, Clone)]
pub struct Report {
    pub errors: Vec<String>,
}

impl Report {
    pub fn ok(&self) -> bool {
        self.errors.is_empty()
    }
}

pub fn check_asset(asset: &Asset) -> Report {
    let mut errors = Vec::new();
    let svg = &asset.svg;

    for forbidden in ["<image", "<foreignObject", "<script", "href=\"http", "data:image"] {
        if svg.contains(forbidden) {
            errors.push(format!("forbidden content: {forbidden}"));
        }
    }
    if !svg.contains("viewBox=\"") {
        errors.push("missing viewBox".into());
    }
    if svg.len() > 200_000 {
        errors.push("svg too large".into());
    }
    if !svg.contains("fill=\"#") && !svg.contains("stroke=\"#") {
        errors.push("no fill or stroke".into());
    }

    let title_len = asset.title.chars().count();
    if title_len == 0 || title_len > 70 {
        errors.push(format!("title length {title_len} outside 1..=70"));
    }
    if asset.title.contains(',') {
        errors.push("title contains comma".into());
    }
    if asset.keywords.len() < 10 || asset.keywords.len() > 50 {
        errors.push(format!("keyword count {} outside 10..=50", asset.keywords.len()));
    }
    let mut seen = std::collections::HashSet::new();
    for kw in &asset.keywords {
        if kw.is_empty() || kw.chars().any(|c| c.is_uppercase()) {
            errors.push(format!("invalid keyword: {kw}"));
        }
        if !seen.insert(kw.clone()) {
            errors.push(format!("duplicate keyword: {kw}"));
        }
    }

    Report { errors }
}
