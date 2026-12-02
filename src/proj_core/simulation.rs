use crate::proj_core::{Error, Grid, Position, cell::Cell, rule::Rule};

pub struct Simulation<C: Cell, R: Rule<C>> {
    grid: Grid<C>,
    rule: R,
    generation_count: u64,
}

impl<C: Cell, R: Rule<C>> Simulation<C, R> {
    pub fn new(grid: Grid<C>, rule: R) -> Self {
        Simulation {
            grid,
            rule,
            generation_count: 0,
        }
    }

    pub fn step(&mut self) -> Result<(), Error> {
        self.grid.calculate_next_generation(&self.rule)?;
        self.generation_count += 1;
        Ok(())
    }

    pub fn grid(&self) -> &Grid<C> {
        &self.grid
    }

    /// Edits one cell by hand
    pub fn cycle_cell_state_at(&mut self, pos: Position) -> Result<(), Error> {
        self.grid.cycle_cell_state_at(pos)
    }

    pub fn generation_count(&self) -> u64 {
        self.generation_count
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        parsing::parser::parse_text,
        proj_core::{
            EdgeMode,
            automata::gol::{GOLCell, GOLRule},
        },
    };

    const BLINKER_VERTICAL: &str = ".#.\n.#.\n.#.\n";
    const BLINKER_HORIZONTAL: &str = "...\n###\n...\n";

    fn blinker() -> Simulation<GOLCell, GOLRule> {
        let pattern = parse_text(BLINKER_VERTICAL).unwrap();
        let grid = Grid::new(3, 3, Some(pattern), EdgeMode::Dead).unwrap();
        Simulation::new(grid, GOLRule)
    }

    #[test]
    fn starts_at_generation_zero() {
        let simulation = blinker();

        assert_eq!(simulation.generation_count(), 0);
        assert_eq!(simulation.grid().to_string(), BLINKER_VERTICAL);
    }

    #[test]
    fn step_computes_next_generation_and_counts_it() {
        let mut simulation = blinker();

        simulation.step().unwrap();
        assert_eq!(simulation.generation_count(), 1);
        assert_eq!(simulation.grid().to_string(), BLINKER_HORIZONTAL);

        simulation.step().unwrap();
        assert_eq!(simulation.generation_count(), 2);
        assert_eq!(simulation.grid().to_string(), BLINKER_VERTICAL);
    }

    #[test]
    fn editing_a_cell_does_not_count_as_a_generation() {
        let mut simulation = blinker();

        simulation.cycle_cell_state_at(Position::new(0, 0)).unwrap();
        assert_eq!(simulation.generation_count(), 0);
        assert_eq!(simulation.grid().to_string(), "##.\n.#.\n.#.\n");
    }
}
