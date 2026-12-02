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
        formats::text::parse_text,
        proj_core::{EdgeMode, automata::gol::GOLRule},
    };

    #[test]
    fn step_computes_the_next_generation() {
        let blinker = parse_text(".#.\n.#.\n.#.\n").unwrap();
        let grid = Grid::new(3, 3, Some(blinker), EdgeMode::Dead).unwrap();
        let mut simulation = Simulation::new(grid, GOLRule);

        simulation.step().unwrap();

        assert_eq!(simulation.grid().to_string(), "...\n###\n...\n");
        assert_eq!(simulation.generation_count(), 1);
    }
}
