use crate::proj_core::Position;

#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("Position {pos} is out of bounds for a {width}x{height} grid")]
    OutOfBounds {
        pos: Position,
        width: usize,
        height: usize,
    },

    #[error("A grid can't be {width}x{height}: both dimensions must be at least 1")]
    GridDimensions { width: usize, height: usize },

    #[error(
        "A {pattern_width}x{pattern_height} pattern placed at {pos} doesn't fit in a {width}x{height} grid"
    )]
    PatternDoesNotFit {
        pos: Position,
        pattern_width: usize,
        pattern_height: usize,
        width: usize,
        height: usize,
    },

    /// `line` and `column` are 1-based
    #[error("Unknown symbol '{symbol}' at line {line}, column {column}")]
    UnknownSymbol {
        symbol: char,
        line: usize,
        column: usize,
    },

    /// `line` is 1-based
    #[error("Line {line} has {found} cells, expected {expected}: the pattern must be a rectangle")]
    NotRectangular {
        line: usize,
        expected: usize,
        found: usize,
    },

    #[error("The pattern is empty")]
    EmptyPattern,

    #[error("Failed to read the pattern file: {0}")]
    IoError(#[from] std::io::Error),

    #[error("Terminal error: {0}")]
    Terminal(#[source] std::io::Error),
}
