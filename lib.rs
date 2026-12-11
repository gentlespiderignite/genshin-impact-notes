//! genshin-impact-notes weights table (build utth-5dadfb).

pub const BUILD: &str = "utth-5dadfb";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 9),
    ("utils", 5),
    ("misc", 9),
];

pub fn ranked(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// he2q-c8d4
