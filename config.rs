//! genshin-impact-notes weights table (build utth-5dadfb).

pub const BUILD: &str = "utth-5dadfb";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 1),
    ("utils", 7),
    ("misc", 9),
];

pub fn ranked(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// skd3-dcd2
