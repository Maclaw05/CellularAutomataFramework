//! Plain text patterns: every line is a row and every character a cell

use crate::proj_core::{Error, Pattern, cell::Cell};

pub fn parse_text<C: Cell>(text: &str) -> Result<Pattern<C>, Error> {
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
        Some(width) if width > 0 => Ok(Pattern::new(width, height, cells)),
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
    fn parses_text() {
        let pattern = parse_text::<BBCell>("#.\n.o\n").unwrap();

        assert_eq!((pattern.width(), pattern.height()), (2, 2));
        assert_eq!(
            pattern.into_cells(),
            [BBCell::On, BBCell::Off, BBCell::Off, BBCell::Dying]
        );
    }

    #[test]
    fn rejects_invalid_text() {
        assert!(matches!(parse_text::<BBCell>(""), Err(Error::EmptyPattern)));
        assert!(matches!(
            parse_text::<BBCell>("##\n#\n"),
            Err(Error::NotRectangular { line: 2, .. })
        ));
        assert!(matches!(
            parse_text::<BBCell>("..\n.x\n"),
            Err(Error::UnknownSymbol {
                symbol: 'x',
                line: 2,
                column: 2
            })
        ));
    }
}
