pub mod rle;
pub mod text;

use std::{fs, path::Path};

use crate::proj_core::{Error, Pattern, cell::Cell};

pub fn parse_file<C: Cell>(file_path: &Path, rule: &str) -> Result<Pattern<C>, Error> {
    let content = fs::read_to_string(file_path)?;
    match file_path.extension() {
        Some(extension) if extension.eq("rle") => rle::parse_rle(&content, rule),
        _ => text::parse_text(&content),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::proj_core::automata::gol::GOLCell;

    #[test]
    fn reads_rle_by_extension() {
        let path = Path::new("patterns/gosper_gun.rle");
        let pattern = parse_file::<GOLCell>(path, "gol").unwrap();

        assert_eq!((pattern.width(), pattern.height()), (36, 9));
    }

    #[test]
    fn reports_missing_file() {
        let result = parse_file::<GOLCell>(Path::new("no/such/pattern.txt"), "gol");

        assert!(matches!(result, Err(Error::ReadFile(_))));
    }
}
