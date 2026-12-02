use std::{fs, path::Path};

use crate::proj_core::{Error, Grid, Pattern, cell::Cell};

const ROW_END: char = '$';
const PATTERN_END: char = '!';
const MAX_LINE_LENGTH: usize = 70;

pub fn parse_rle<C: Cell>(text: &str, rule: &str) -> Result<Pattern<C>, Error> {
    let mut lines = text
        .lines()
        .enumerate()
        .map(|(index, line)| (index + 1, line))
        .skip_while(|(_, line)| line.starts_with('#') || line.trim().is_empty());

    let (_, header_line) = lines.next().ok_or(Error::EmptyPattern)?;
    let header = parse_rle_header(header_line)?;
    if let Some(file_rule) = header.rule
        && file_rule != rule
    {
        return Err(Error::RuleMismatch {
            file: file_rule.to_string(),
            chosen: rule.to_string(),
        });
    }

    let mut reader = RleReader::new(header.width, header.height);
    for (line_number, line) in lines {
        if reader.read_line(line, line_number)? {
            break;
        }
    }
    Ok(reader.into_pattern())
}

pub struct RleHeader<'a> {
    pub width: usize,
    pub height: usize,
    pub rule: Option<&'a str>,
}

pub fn parse_rle_header(line: &str) -> Result<RleHeader<'_>, Error> {
    let invalid = || Error::InvalidRleHeader {
        header: line.to_string(),
    };
    let mut parts = line.split(',');
    let width = parts.next().and_then(parse_x).ok_or_else(invalid)?;
    let height = parts.next().and_then(parse_y).ok_or_else(invalid)?;
    let rule = match parts.next() {
        Some(part) => Some(parse_rule(part).ok_or_else(invalid)?),
        None => None,
    };
    if parts.next().is_some() || width.checked_mul(height).is_none() {
        return Err(invalid());
    }
    if width == 0 || height == 0 {
        return Err(Error::EmptyPattern);
    }
    Ok(RleHeader {
        width,
        height,
        rule,
    })
}

fn parse_x(part: &str) -> Option<usize> {
    header_value(part, "x")?.parse().ok()
}

fn parse_y(part: &str) -> Option<usize> {
    header_value(part, "y")?.parse().ok()
}

fn parse_rule(part: &str) -> Option<&str> {
    header_value(part, "rule").filter(|rule| !rule.is_empty())
}

fn header_value<'a>(part: &'a str, key: &str) -> Option<&'a str> {
    let (name, value) = part.split_once('=')?;
    (name.trim() == key).then_some(value.trim())
}

struct RleReader<C: Cell> {
    width: usize,
    height: usize,
    cells: Vec<C>,
    row: usize,
    col: usize,
    /// The count read so far for the next group, 0 when there was none
    count: usize,
}

impl<C: Cell> RleReader<C> {
    fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            cells: vec![C::default(); width * height],
            row: 0,
            col: 0,
            count: 0,
        }
    }

    /// Reads one line of groups, `true` once the closing `!` is reached
    fn read_line(&mut self, line: &str, line_number: usize) -> Result<bool, Error> {
        for (index, symbol) in line.chars().enumerate() {
            if symbol.is_whitespace() {
                continue;
            }
            if let Some(digit) = symbol.to_digit(10) {
                self.count = self.count.saturating_mul(10).saturating_add(digit as usize);
                continue;
            }

            let repeat = self.count.max(1);
            self.count = 0;
            match symbol {
                PATTERN_END => return Ok(true),
                ROW_END => self.next_rows(repeat),
                _ => self.insert(symbol, repeat, line_number, index + 1)?,
            }
        }
        Ok(false)
    }

    fn next_rows(&mut self, repeat: usize) {
        self.row = self.row.saturating_add(repeat);
        self.col = 0;
    }

    fn insert(
        &mut self,
        symbol: char,
        repeat: usize,
        line: usize,
        column: usize,
    ) -> Result<(), Error> {
        let cell = C::convert_from_char(symbol).ok_or(Error::UnknownSymbol {
            symbol,
            line,
            column,
        })?;
        for _ in 0..repeat {
            if self.col >= self.width || self.row >= self.height {
                return Err(Error::RleExceedsHeader {
                    line,
                    column,
                    width: self.width,
                    height: self.height,
                });
            }
            self.cells[self.row * self.width + self.col] = cell.clone();
            self.col += 1;
        }
        Ok(())
    }

    fn into_pattern(self) -> Pattern<C> {
        Pattern::new(self.width, self.height, self.cells)
    }
}

pub fn serialize_rle<C: Cell>(grid: &Grid<C>, rule: &str) -> Result<String, Error> {
    let mut tokens = Vec::new();
    let mut row_ends = 0;
    for (index, row) in grid.rows().enumerate() {
        if index > 0 {
            row_ends += 1;
        }
        let groups = group_rows(row)?;
        if !groups.is_empty() {
            if row_ends > 0 {
                tokens.push(group_token(row_ends, ROW_END));
                row_ends = 0;
            }
            tokens.extend(
                groups
                    .into_iter()
                    .map(|(count, symbol)| group_token(count, symbol)),
            );
        }
    }
    tokens.push(PATTERN_END.to_string());

    let header = format!("x = {}, y = {}, rule = {rule}", grid.width(), grid.height());
    Ok(format!("{header}\n{}\n", wrap_lines(&tokens)))
}

pub fn save_rle<C: Cell>(grid: &Grid<C>, rule: &str, path: &Path) -> Result<(), Error> {
    fs::write(path, serialize_rle(grid, rule)?).map_err(Error::WriteFile)
}

fn group_rows<C: Cell>(row: &[C]) -> Result<Vec<(usize, char)>, Error> {
    let mut groups: Vec<(usize, &C)> = Vec::new();
    for cell in row {
        match groups.last_mut() {
            Some((count, last)) if *last == cell => *count += 1,
            _ => groups.push((1, cell)),
        }
    }
    if groups
        .last()
        .is_some_and(|(_, cell)| **cell == C::default())
    {
        groups.pop();
    }
    groups
        .into_iter()
        .map(|(count, cell)| Ok((count, rle_symbol(cell)?)))
        .collect()
}

fn rle_symbol<C: Cell>(cell: &C) -> Result<char, Error> {
    let symbol = cell.convert_to_char();
    let clashes = symbol.is_ascii_digit()
        || symbol.is_whitespace()
        || matches!(symbol, ROW_END | PATTERN_END);
    let read_back = C::convert_from_char(symbol).is_some_and(|parsed| parsed == *cell);
    if clashes || !read_back {
        return Err(Error::UnserializableCell { symbol });
    }
    Ok(symbol)
}

fn group_token(count: usize, symbol: char) -> String {
    match count {
        1 => symbol.to_string(),
        _ => format!("{count}{symbol}"),
    }
}

fn wrap_lines(tokens: &[String]) -> String {
    let mut text = String::new();
    let mut line_length = 0;
    for token in tokens {
        let length = token.chars().count();
        if line_length > 0 && line_length + length > MAX_LINE_LENGTH {
            text.push('\n');
            line_length = 0;
        }
        text.push_str(token);
        line_length += length;
    }
    text
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::{
        formats::text::parse_text,
        proj_core::{
            EdgeMode, Position,
            automata::{
                bb::BBCell,
                langton::{Colour, Direction, LangtonCell},
            },
        },
    };

    const GLIDER: &str = ".#.\n..#\n###\n";
    const GLIDER_RLE: &str = "x = 3, y = 3, rule = bb\n.#$2.#$3#!\n";

    #[test]
    fn parses_rle() {
        let pattern = parse_rle::<BBCell>(GLIDER_RLE, "bb").unwrap();

        assert_eq!(
            pattern.into_cells(),
            parse_text::<BBCell>(GLIDER).unwrap().into_cells()
        );
    }

    #[test]
    fn rejects_invalid_rle() {
        assert!(matches!(
            parse_rle::<BBCell>("x = 3\n!", "bb"),
            Err(Error::InvalidRleHeader { .. })
        ));
        assert!(matches!(
            parse_rle::<BBCell>(GLIDER_RLE, "gol"),
            Err(Error::RuleMismatch { .. })
        ));
        assert!(matches!(
            parse_rle::<BBCell>("x = 2, y = 1\n3#!", "bb"),
            Err(Error::RleExceedsHeader { .. })
        ));
    }

    #[test]
    fn serializes_rle() {
        let glider = parse_text(GLIDER).unwrap();
        let grid = Grid::<BBCell>::new(3, 3, Some(glider), EdgeMode::Dead).unwrap();

        assert_eq!(serialize_rle(&grid, "bb").unwrap(), GLIDER_RLE);
    }

    #[test]
    fn rejects_what_can_not_be_saved() {
        let white = parse_text::<LangtonCell>(".").unwrap();
        let mut grid = Grid::new(1, 1, Some(white), EdgeMode::Dead).unwrap();
        let missing_dir = Path::new("no/such/directory/pattern.rle");
        assert!(matches!(
            save_rle(&grid, "langton", missing_dir),
            Err(Error::WriteFile(_))
        ));

        // two ants in one cell are shown as `2`, which RLE reads as a count
        let two_ants = BTreeSet::from([Direction::Up, Direction::Down]);
        let cell = LangtonCell::Ants(Colour::White, two_ants);
        grid.set_cell_at(cell, Position::new(0, 0)).unwrap();
        assert!(matches!(
            serialize_rle(&grid, "langton"),
            Err(Error::UnserializableCell { symbol: '2' })
        ));
    }
}
