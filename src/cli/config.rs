use projekt_1::{
    parsing::parser::{ParsedGrid, parse_file},
    proj_core::{EdgeMode, Error, cell::Cell},
};

use crate::cli::parser_args::Args;

pub struct GridArgs<C: Cell> {
    width: usize,
    height: usize,
    parsed_grid: Option<ParsedGrid<C>>,
    edge_mode: EdgeMode,
}

impl<C: Cell> GridArgs<C> {
    /// Same order as the parameters of `Grid::new`
    pub fn into_tuple(self) -> (usize, usize, Option<ParsedGrid<C>>, EdgeMode) {
        (self.width, self.height, self.parsed_grid, self.edge_mode)
    }
}

pub struct SimulationArgs {
    delay: u64,
    steps: u64,
}

impl SimulationArgs {
    /// `(delay, steps)` for the main loop
    pub fn into_tuple(self) -> (u64, u64) {
        (self.delay, self.steps)
    }
}

pub fn parse_args<C: Cell>(args: &Args) -> Result<(GridArgs<C>, SimulationArgs), Error> {
    let parsed_grid = match &args.file_path {
        Some(file_path) => Some(parse_file(&file_path)?),
        None => None,
    };

    let grid_args = GridArgs {
        width: args.width,
        height: args.height,
        parsed_grid,
        edge_mode: args.edge_mode.into(),
    };

    let simulation_args = SimulationArgs {
        delay: args.delay,
        steps: args.steps,
    };

    Ok((grid_args, simulation_args))
}
