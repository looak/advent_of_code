//! Small helpers shared between the Advent of Code years.

/// Absolute path to a file in the calling crate's `inputs/` folder.
///
/// Resolved at compile time, so it works no matter which directory
/// `cargo run` is started from.
#[macro_export]
macro_rules! input_path {
    ($name:expr) => {
        concat!(env!("CARGO_MANIFEST_DIR"), "/inputs/", $name)
    };
}

/// Contents of a file in the calling crate's `inputs/` folder.
///
/// ```ignore
/// let input = aoc_helpers::input!("day_01.txt");
/// ```
#[macro_export]
macro_rules! input {
    ($name:expr) => {
        $crate::read_input($crate::input_path!($name))
    };
}

/// Reads a whole input file, panicking with the path if it is missing.
pub fn read_input(path: &str) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("could not read {path}: {e}"))
}
