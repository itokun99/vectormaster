pub mod icons;

use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct Asset {
    pub family: String,
    pub variant: String,
    pub svg: String,
    pub title: String,
    pub keywords: Vec<String>,
    pub category: i32,
    pub seed: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Family {
    Icons,
}

impl Family {
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "icons" => Some(Self::Icons),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Icons => "icons",
        }
    }
}

pub fn generate(family: Family, seed: u64) -> Asset {
    match family {
        Family::Icons => icons::generate(seed),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn deterministic_and_valid() {
        let a = super::generate(super::Family::Icons, 7);
        let b = super::generate(super::Family::Icons, 7);
        assert_eq!(a.svg, b.svg);
        let report = crate::validate::check_asset(&a);
        assert!(report.ok(), "{:?}", report.errors);
    }
}
