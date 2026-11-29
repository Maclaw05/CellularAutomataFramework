use std::{fs, path::Path};

use crate::proj_core::{Error, cell::Cell};

pub struct ParsedGrid<C: Cell> {
    width: usize,
    height: usize,
    cells: Vec<C>,
}

impl<C: Cell> ParsedGrid<C> {
    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn into_cells(self) -> Vec<C> {
        self.cells
    }
}

pub fn parse_file<C: Cell>(file_path: &Path) -> Result<ParsedGrid<C>, Error> {
    let text = fs::read_to_string(file_path)?;
    parse_text(&text)
}

pub fn parse_text<C: Cell>(text: &str) -> Result<ParsedGrid<C>, Error> {
    let mut cells = Vec::new();
    let mut width = None;
    let mut height = 0;

    for (index, line) in text.lines().enumerate() {
        let row = parse_line(line, index + 1)?;
        let expected = *width.get_or_insert(row.len());
        if row.len() != expected {
            return Err(Error::NotRectangular {
                line: index + 1,
                expected,
                found: row.len(),
            });
        }
        cells.extend(row);
        height += 1;
    }

    match width {
        Some(width) if width > 0 => Ok(ParsedGrid {
            width,
            height,
            cells,
        }),
        _ => Err(Error::EmptyPattern),
    }
}

fn parse_line<C: Cell>(line: &str, line_number: usize) -> Result<Vec<C>, Error> {
    line.chars()
        .enumerate()
        .map(|(index, symbol)| {
            C::convert_from_char(symbol).ok_or(Error::UnknownSymbol {
                symbol,
                line: line_number,
                column: index + 1,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::proj_core::automata::bb::BBCell;

    #[test]
    fn parses_text_row_by_row() {
        let pattern = parse_text::<BBCell>("#.o\n.#.\n").unwrap();

        assert_eq!((pattern.width(), pattern.height()), (3, 2));
        assert_eq!(
            pattern.into_cells(),
            [
                BBCell::On,
                BBCell::Off,
                BBCell::Dying,
                BBCell::Off,
                BBCell::On,
                BBCell::Off
            ]
        );
    }

    #[test]
    fn rejects_shorter_and_longer_rows() {
        assert!(matches!(
            parse_text::<BBCell>("##\n#\n"),
            Err(Error::NotRectangular {
                line: 2,
                expected: 2,
                found: 1
            })
        ));
        assert!(matches!(
            parse_text::<BBCell>("#\n##\n#\n"),
            Err(Error::NotRectangular {
                line: 2,
                expected: 1,
                found: 2
            })
        ));
    }

    #[test]
    fn rejects_empty_pattern() {
        assert!(matches!(parse_text::<BBCell>(""), Err(Error::EmptyPattern)));
        assert!(matches!(
            parse_text::<BBCell>("\n"),
            Err(Error::EmptyPattern)
        ));
    }

    #[test]
    fn reports_unknown_symbol_with_line_and_column() {
        assert!(matches!(
            parse_text::<BBCell>("...\n.x.\n"),
            Err(Error::UnknownSymbol {
                symbol: 'x',
                line: 2,
                column: 2
            })
        ));
    }

    #[test]
    fn reports_missing_file_as_io_error() {
        let result = parse_file::<BBCell>(Path::new("no/such/pattern.txt"));

        assert!(matches!(result, Err(Error::IoError(_))));
    }
}
