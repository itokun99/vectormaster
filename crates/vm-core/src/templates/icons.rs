use crate::rng::Rng;
use crate::templates::Asset;

const PALETTES: &[(&str, &str)] = &[
    ("2563eb", "eff6ff"),
    ("dc2626", "fef2f2"),
    ("059669", "ecfdf5"),
    ("7c3aed", "f5f3ff"),
    ("ea580c", "fff7ed"),
    ("0891b2", "ecfeff"),
    ("db2777", "fdf2f8"),
    ("ca8a04", "fefce8"),
];

const SHAPES: &[&str] = &[
    "circle", "square", "triangle", "hexagon", "diamond", "star", "plus", "ring",
];

const ICON_NOUNS: &[&str] = &[
    "abstract icon", "geometric icon", "minimal icon", "flat icon", "app icon",
    "vector badge", "symbol icon", "shape icon",
];

const KEYWORDS: &[&str] = &[
    "icon", "vector", "flat", "minimal", "geometric", "symbol", "sign", "ui",
    "app", "button", "badge", "abstract", "simple", "modern", "design",
    "element", "shape", "background", "isolated", "clean", "eps", "svg",
    "graphic", "template", "web",
];

pub fn generate(seed: u64) -> Asset {
    let mut rng = Rng::new(seed);
    let (primary, light) = *rng.pick(PALETTES);
    let shape = *rng.pick(SHAPES);
    let inner = *rng.pick(SHAPES);
    let container = *rng.pick(&["none", "circle", "rounded_square"]);
    let filled = rng.range(0, 2) == 0;
    let stroke_w = 20 + rng.range(0, 5) * 8;
    let noun = *rng.pick(ICON_NOUNS);
    let variant = format!("{shape}-{inner}");

    let mut body = String::new();
    let cx = 500.0;
    let cy = 500.0;

    match container {
        "circle" => body.push_str(&format!(
            "<circle cx=\"{cx}\" cy=\"{cy}\" r=\"420\" fill=\"#{light}\"/>"
        )),
        "rounded_square" => body.push_str(&format!(
            "<rect x=\"80\" y=\"80\" width=\"840\" height=\"840\" rx=\"160\" fill=\"#{light}\"/>"
        )),
        _ => {}
    }

    let style = if filled {
        format!("fill=\"#{primary}\"")
    } else {
        format!("fill=\"none\" stroke=\"#{primary}\" stroke-width=\"{stroke_w}\" stroke-linejoin=\"round\"")
    };

    body.push_str(&shape_element(shape, 500.0, 500.0, 260.0, &style, primary));
    body.push_str(&shape_element(inner, 500.0, 500.0, 120.0, &if filled {
        format!("fill=\"#{light}\"")
    } else {
        format!("fill=\"none\" stroke=\"#{primary}\" stroke-width=\"{stroke_w}\" stroke-linejoin=\"round\"")
    }, primary));

    let svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 1000 1000\" width=\"1000\" height=\"1000\">{body}</svg>"
    );

    let title = format!(
        "{} grayscale {} {} vector {}",
        capitalize(&noun),
        shape,
        inner,
        if filled { "solid" } else { "outline" }
    );
    let title = truncate_title(&title);

    let mut keywords: Vec<String> = KEYWORDS.iter().map(|k| k.to_string()).collect();
    keywords.push(shape.to_string());
    keywords.push(inner.to_string());
    keywords.push(if filled { "solid".into() } else { "outline".into() });
    keywords.push(noun.into());
    keywords.sort();
    keywords.dedup();
    keywords.truncate(25);

    Asset {
        family: "icons".into(),
        variant,
        svg,
        title,
        keywords,
        category: 11,
        seed,
    }
}

fn shape_element(shape: &str, cx: f64, cy: f64, r: f64, style: &str, color: &str) -> String {
    match shape {
        "circle" => format!("<circle cx=\"{cx}\" cy=\"{cy}\" r=\"{r}\" {style}/>"),
        "square" => format!(
            "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{}\" {style}/>",
            cx - r, cy - r, r * 2.0, r * 2.0, r * 0.18
        ),
        "triangle" => format!(
            "<polygon points=\"{cx},{y1} {x2},{y2} {x3},{y2}\" {style}/>",
            y1 = cy - r * 0.95,
            x2 = cx + r * 0.95,
            y2 = cy + r * 0.75,
            x3 = cx - r * 0.95
        ),
        "diamond" => format!(
            "<polygon points=\"{cx},{y1} {x2},{cy} {cx},{y2} {x3},{cy}\" {style}/>",
            y1 = cy - r,
            x2 = cx + r,
            y2 = cy + r,
            x3 = cx - r
        ),
        "hexagon" => polygon(6, cx, cy, r, 0.0, style),
        "star" => polygon(5, cx, cy, r, r * 0.45, style),
        "plus" => {
            let a = r * 0.36;
            let (x1, x2, y1, y2) = (cx - a, cx + a, cy - r, cy + r);
            format!(
                "<path d=\"M{x1} {y1}H{x2}V{}H{}V{}H{x1}V{}H{}V{y2}H{x1}Z\" {style}/>",
                cy - a, cx + a, cy + a, cy + a, cx - a
            )
        }
        "ring" => format!(
            "<circle cx=\"{cx}\" cy=\"{cy}\" r=\"{r}\" fill=\"none\" stroke=\"#{color}\" stroke-width=\"{}\"/>",
            r * 0.25
        ),
        _ => format!("<circle cx=\"{cx}\" cy=\"{cy}\" r=\"{r}\" {style}/>"),
    }
}

fn polygon(points: usize, cx: f64, cy: f64, outer: f64, inner: f64, style: &str) -> String {
    let n = if points == 5 { 10 } else { points };
    let mut pts = Vec::with_capacity(n);
    for i in 0..n {
        let r = if points == 5 {
            if i % 2 == 0 { outer } else { inner }
        } else {
            outer
        };
        let angle = std::f64::consts::TAU * (i as f64) / (n as f64) - std::f64::consts::FRAC_PI_2;
        pts.push(format!("{:.1},{:.1}", cx + r * angle.cos(), cy + r * angle.sin()));
    }
    format!("<polygon points=\"{}\" {style}/>", pts.join(" "))
}

fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) => c.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

fn truncate_title(title: &str) -> String {
    let cleaned: String = title.chars().filter(|c| *c != ',').collect();
    if cleaned.chars().count() <= 70 {
        cleaned
    } else {
        cleaned.chars().take(70).collect()
    }
}
