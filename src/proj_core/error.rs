use crate::proj_core::Position;

#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("Position {pos} is out of bounds for a {width}x{height} grid")]
    PositionOutOfBounds {
        pos: Position,
        width: usize,
        height: usize,
    },

    #[error("A grid can't be {width}x{height}: both dimensions must be at least 1")]
    InvalidGridDimensions { width: usize, height: usize },

    #[error(
        "A {pattern_width}x{pattern_height} pattern placed at {pos} doesn't fit in a {width}x{height} grid"
    )]
    PatternOutOfBounds {
        pos: Position,
        pattern_width: usize,
        pattern_height: usize,
        width: usize,
        height: usize,
    },

    #[error("Unknown symbol '{symbol}' at line {line}, column {column}")]
    UnknownSymbol {
        symbol: char,
        line: usize,
        column: usize,
    },

    #[error("Line {line} has {found} cells, expected {expected}: the pattern must be a rectangle")]
    NotRectangular {
        line: usize,
        expected: usize,
        found: usize,
    },

    #[error("The pattern is empty")]
    EmptyPattern,

    #[error(
        "Invalid RLE header '{header}': expected 'x = <width>, y = <height>', optionally followed by ', rule = <rule>'"
    )]
    InvalidRleHeader { header: String },

    #[error("The pattern is for the '{file}' rule, but '{chosen}' was chosen")]
    RuleMismatch { file: String, chosen: String },

    #[error(
        "RLE data at line {line}, column {column} goes beyond the declared {width}x{height} size"
    )]
    RleExceedsHeader {
        line: usize,
        column: usize,
        width: usize,
        height: usize,
    },

    #[error(
        "A cell shown as '{symbol}' can't be saved: it isn't read back as the same cell or clashes with the RLE syntax"
    )]
    UnserializableCell { symbol: char },

    #[error("Failed to read the pattern file: {0}")]
    ReadFile(#[from] std::io::Error),

    #[error("Failed to write the pattern file: {0}")]
    WriteFile(#[source] std::io::Error),

    #[error("Terminal error: {0}")]
    Terminal(#[source] std::io::Error),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terminal_error_shows_its_cause() {
        let error = Error::Terminal(std::io::Error::other("no terminal"));

        assert_eq!(error.to_string(), "Terminal error: no terminal");
    }
}
