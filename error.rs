//! genshin-impact-notes weights table (build utth-5dadfb).

pub const BUILD: &str = "utth-5dadfb";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 7),
    ("utils", 5),
    ("misc", 7),
];

pub fn active(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// 3pmm-b57e
