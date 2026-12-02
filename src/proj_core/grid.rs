use std::fmt::{self};

use crate::proj_core::{Error, Pattern, Position, cell::Cell, edge_mode::EdgeMode, rule::Rule};

pub struct Grid<C: Cell> {
    width: usize,
    height: usize,
    cells: Vec<C>,
    edge_mode: EdgeMode,
    empty_cell: C,
}

impl<C: Cell> Grid<C> {
    pub fn new(
        width: usize,
        height: usize,
        pattern: Option<Pattern<C>>,
        edge_mode: EdgeMode,
    ) -> Result<Self, Error> {
        if width < 1 || height < 1 {
            return Err(Error::InvalidGridDimensions { width, height });
        }

        let mut grid = Grid {
            width,
            height,
            cells: vec![C::default(); width * height],
            edge_mode,
            empty_cell: C::default(),
        };

        match pattern {
            Some(pattern) => grid.paste_in_the_middle(pattern)?,
            None => grid.randomize_grid(),
        }

        Ok(grid)
    }

    fn paste_in_the_middle(&mut self, pattern: Pattern<C>) -> Result<(), Error> {
        let row = (self.height as i64 - pattern.height() as i64) / 2;
        let col = (self.width as i64 - pattern.width() as i64) / 2;
        self.paste_pattern(pattern, Position::new(row, col))
    }

    fn randomize_grid(&mut self) {
        let mut rng = rand::rng();
        let distribution = C::default();
        for cell in &mut self.cells {
            *cell = distribution.sample(&mut rng);
        }
    }

    pub fn paste_pattern(&mut self, pattern: Pattern<C>, top_left: Position) -> Result<(), Error> {
        let (pattern_width, pattern_height) = (pattern.width(), pattern.height());
        let bottom_right =
            top_left + Position::new(pattern_height as i64 - 1, pattern_width as i64 - 1);

        if !self.is_pos_within_bounds(top_left) || !self.is_pos_within_bounds(bottom_right) {
            return Err(Error::PatternOutOfBounds {
                pos: top_left,
                pattern_width,
                pattern_height,
                width: self.width,
                height: self.height,
            });
        }

        for (i, cell) in pattern.into_cells().into_iter().enumerate() {
            let offset = Position::new((i / pattern_width) as i64, (i % pattern_width) as i64);
            self.set_cell_at(cell, top_left + offset)?;
        }

        Ok(())
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn get_cell_at(&self, pos: Position) -> Result<&C, Error> {
        let index = self.index_of(pos)?;
        self.cells.get(index).ok_or_else(|| self.out_of_bounds(pos))
    }

    pub fn set_cell_at(&mut self, cell: C, pos: Position) -> Result<(), Error> {
        let index = self.index_of(pos)?;
        match self.cells.get_mut(index) {
            Some(curr_cell) => {
                *curr_cell = cell;
                Ok(())
            }
            None => Err(self.out_of_bounds(pos)),
        }
    }

    pub fn cycle_cell_state_at(&mut self, pos: Position) -> Result<(), Error> {
        let next = self.get_cell_at(pos)?.next_state();
        self.set_cell_at(next, pos)
    }

    fn index_of(&self, pos: Position) -> Result<usize, Error> {
        let (row, col) = pos.get_value();
        if self.is_pos_within_bounds(pos) {
            return Ok(row as usize * self.width + col as usize);
        }
        Err(self.out_of_bounds(pos))
    }

    fn is_pos_within_bounds(&self, pos: Position) -> bool {
        let (row, col) = pos.get_value();
        !(row < 0 || row >= self.height as i64 || col < 0 || col >= self.width as i64)
    }

    fn out_of_bounds(&self, pos: Position) -> Error {
        Error::PositionOutOfBounds {
            pos,
            width: self.width,
            height: self.height,
        }
    }

    pub fn calculate_next_generation(&mut self, rule: &impl Rule<C>) -> Result<(), Error> {
        let neighbourhood = rule.get_neighbourhood();
        let mut new_cells: Vec<C> = Vec::with_capacity(self.height * self.width);

        for i in 0..self.height {
            for j in 0..self.width {
                let curr_pos = Position::new(i as i64, j as i64);
                let curr_cell = self.get_cell_at(curr_pos)?;

                let neighbours: Vec<&C> = neighbourhood
                    .get_neighbours_positions(curr_pos)
                    .into_iter()
                    .map(|pos| self.get_neighbour_cell(pos))
                    .collect();

                new_cells.push(rule.get_next_state(curr_cell, &neighbours));
            }
        }

        self.cells = new_cells;

        Ok(())
    }

    fn get_neighbour_cell(&self, pos: Position) -> &C {
        let pos = match self.edge_mode {
            EdgeMode::Dead => pos,
            EdgeMode::Wrap => pos.wrap(self.width, self.height),
        };
        match self.get_cell_at(pos) {
            Ok(cell) => cell,
            Err(_) => &self.empty_cell,
        }
    }

    pub fn rows(&self) -> impl Iterator<Item = &[C]> {
        self.cells.chunks(self.width)
    }

    pub fn iter(&self) -> impl Iterator<Item = (Position, &C)> {
        self.cells.iter().enumerate().map(|pair| {
            let row = (pair.0 / self.width) as i64;
            let col = (pair.0 % self.width) as i64;
            (Position::new(row, col), pair.1)
        })
    }
}

impl<C: Cell> fmt::Display for Grid<C> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for i in 0..self.height {
            for j in 0..self.width {
                write!(f, "{}", self.cells[i * self.width + j].convert_to_char())?;
            }
            writeln!(f)?
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{formats::text::parse_text, proj_core::automata::bb::BBCell};

    fn grid(text: &str, edge_mode: EdgeMode) -> Grid<BBCell> {
        let pattern = parse_text(text).unwrap();
        Grid::new(pattern.width(), pattern.height(), Some(pattern), edge_mode).unwrap()
    }

    #[test]
    fn pattern_is_pasted_in_the_middle() {
        let pattern = parse_text("#o").unwrap();
        let grid = Grid::<BBCell>::new(4, 3, Some(pattern), EdgeMode::Dead).unwrap();

        assert_eq!(grid.to_string(), "....\n.#o.\n....\n");
    }

    #[test]
    fn new_rejects_bad_sizes() {
        let too_big = parse_text("###").unwrap();

        assert!(matches!(
            Grid::<BBCell>::new(0, 3, None, EdgeMode::Dead),
            Err(Error::InvalidGridDimensions { .. })
        ));
        assert!(matches!(
            Grid::<BBCell>::new(2, 2, Some(too_big), EdgeMode::Dead),
            Err(Error::PatternOutOfBounds { .. })
        ));
    }

    #[test]
    fn get_and_set_cell() {
        let mut grid = grid("..\n..", EdgeMode::Dead);

        grid.set_cell_at(BBCell::On, Position::new(1, 0)).unwrap();

        assert_eq!(grid.get_cell_at(Position::new(1, 0)).unwrap(), &BBCell::On);
        assert!(matches!(
            grid.get_cell_at(Position::new(2, 0)),
            Err(Error::PositionOutOfBounds { .. })
        ));
    }

    #[test]
    fn edge_modes() {
        let outside = Position::new(2, 2);

        // Dead: outside the grid there are only empty cells
        let dead = grid("#.\n..", EdgeMode::Dead);
        assert_eq!(dead.get_neighbour_cell(outside), &BBCell::Off);
        // Wrap: (2, 2) wraps around to (0, 0)
        let wrap = grid("#.\n..", EdgeMode::Wrap);
        assert_eq!(wrap.get_neighbour_cell(outside), &BBCell::On);
    }
}
