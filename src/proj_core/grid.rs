use std::fmt::{self};

use crate::{
    parsing::parser::ParsedGrid,
    proj_core::{Error, Position, cell::Cell, edge_mode::EdgeMode, rule::Rule},
};

pub struct Grid<C: Cell> {
    width: usize,
    height: usize,
    cells: Vec<C>,
    edge_mode: EdgeMode,
    empty_cell: C,
}

pub struct Starting {}

impl<C: Cell> Grid<C> {
    pub fn new(
        width: usize,
        height: usize,
        parsed_grid: Option<ParsedGrid<C>>,
        edge_mode: EdgeMode,
    ) -> Result<Self, Error> {
        if width < 1 || height < 1 {
            return Err(Error::GridDimensions { width, height });
        }

        let mut grid = Grid {
            width,
            height,
            cells: vec![C::default(); width * height],
            edge_mode,
            empty_cell: C::default(),
        };

        match parsed_grid {
            Some(parsed_grid) => grid.handle_parsed_grid(parsed_grid)?,
            None => grid.randomize_grid(),
        }

        Ok(grid)
    }

    fn handle_parsed_grid(&mut self, parsed_grid: ParsedGrid<C>) -> Result<(), Error> {
        let row = (self.height as i64 - parsed_grid.height() as i64) / 2;
        let col = (self.width as i64 - parsed_grid.width() as i64) / 2;
        self.paste(parsed_grid, Position::new(row, col))
    }

    fn randomize_grid(&mut self) {
        let mut rng = rand::rng();
        let distribution = C::default();
        for cell in &mut self.cells {
            *cell = distribution.sample(&mut rng);
        }
    }

    pub fn paste(&mut self, pattern: ParsedGrid<C>, top_left: Position) -> Result<(), Error> {
        let (pattern_width, pattern_height) = (pattern.width(), pattern.height());
        let bottom_right =
            top_left + Position::new(pattern_height as i64 - 1, pattern_width as i64 - 1);

        if !self.is_pos_within_bounds(top_left) || !self.is_pos_within_bounds(bottom_right) {
            return Err(Error::PatternDoesNotFit {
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
        Error::OutOfBounds {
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

    pub fn iter(&self) -> impl Iterator<Item = (Position, &C)> {
        self.cells.iter().enumerate().map(|pair| {
            let row = (pair.0 / self.width) as i64;
            let col = (pair.0 % self.width) as i64;
            return (Position::new(row, col), pair.1);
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
    use crate::{parsing::parser::parse_text, proj_core::automata::bb::BBCell};

    fn pattern(text: &str) -> ParsedGrid<BBCell> {
        parse_text(text).unwrap()
    }

    /// A single `Off` cell pasted in the middle leaves the whole grid `Off`
    fn empty_grid(width: usize, height: usize) -> Grid<BBCell> {
        Grid::new(width, height, Some(pattern(".")), EdgeMode::Dead).unwrap()
    }

    #[test]
    fn new_rejects_zero_dimensions() {
        assert!(matches!(
            Grid::<BBCell>::new(0, 3, None, EdgeMode::Dead),
            Err(Error::GridDimensions {
                width: 0,
                height: 3
            })
        ));
        assert!(matches!(
            Grid::<BBCell>::new(3, 0, None, EdgeMode::Wrap),
            Err(Error::GridDimensions {
                width: 3,
                height: 0
            })
        ));
    }

    #[test]
    fn new_pastes_pattern_in_the_middle() {
        let grid = Grid::new(7, 5, Some(pattern("#.#\n.#.")), EdgeMode::Dead).unwrap();

        assert_eq!(
            grid.to_string(),
            ".......\n..#.#..\n...#...\n.......\n.......\n"
        );
    }

    #[test]
    fn new_rejects_pattern_bigger_than_grid() {
        assert!(matches!(
            Grid::new(4, 3, Some(pattern("#####")), EdgeMode::Dead),
            Err(Error::PatternDoesNotFit { .. })
        ));
        assert!(matches!(
            Grid::new(6, 2, Some(pattern("#\n#\n#")), EdgeMode::Dead),
            Err(Error::PatternDoesNotFit { .. })
        ));
    }

    #[test]
    fn new_without_pattern_fills_the_whole_grid() {
        let grid = Grid::<BBCell>::new(6, 4, None, EdgeMode::Dead).unwrap();
        let rows: Vec<String> = grid.to_string().lines().map(String::from).collect();

        assert_eq!(rows.len(), 4);
        assert!(rows.iter().all(|row| row.chars().count() == 6));
    }

    #[test]
    fn paste_copies_pattern_at_position() {
        let mut grid = empty_grid(4, 3);

        grid.paste(pattern("##\n#o"), Position::new(1, 2)).unwrap();

        assert_eq!(grid.to_string(), "....\n..##\n..#o\n");
    }

    #[test]
    fn paste_outside_the_grid_fails_and_leaves_it_unchanged() {
        let mut grid = empty_grid(4, 3);
        let before = grid.to_string();

        for top_left in [
            Position::new(2, 0),
            Position::new(0, 3),
            Position::new(-1, 0),
            Position::new(0, -1),
        ] {
            assert!(matches!(
                grid.paste(pattern("##\n##"), top_left),
                Err(Error::PatternDoesNotFit { .. })
            ));
            assert_eq!(grid.to_string(), before);
        }
    }

    #[test]
    fn get_and_set_cell() {
        let mut grid = empty_grid(3, 2);

        grid.set_cell_at(BBCell::On, Position::new(1, 2)).unwrap();

        assert!(matches!(
            grid.get_cell_at(Position::new(1, 2)),
            Ok(BBCell::On)
        ));
    }

    #[test]
    fn get_and_set_out_of_bounds() {
        let mut grid = empty_grid(3, 2);

        assert!(matches!(
            grid.get_cell_at(Position::new(2, 0)),
            Err(Error::OutOfBounds { .. })
        ));
        assert!(matches!(
            grid.set_cell_at(BBCell::On, Position::new(0, -1)),
            Err(Error::OutOfBounds { .. })
        ));
    }

    #[test]
    fn cycle_cell_changes_only_that_cell() {
        let mut grid = empty_grid(3, 2);

        grid.cycle_cell_state_at(Position::new(1, 2)).unwrap();
        assert_eq!(grid.to_string(), "...\n..#\n");
        grid.cycle_cell_state_at(Position::new(1, 2)).unwrap();
        assert_eq!(grid.to_string(), "...\n..o\n");
    }

    #[test]
    fn cycle_cell_out_of_bounds() {
        let mut grid = empty_grid(3, 2);

        assert!(matches!(
            grid.cycle_cell_state_at(Position::new(2, 0)),
            Err(Error::OutOfBounds { .. })
        ));
    }
}
