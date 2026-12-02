mod cli;
mod tui;

use std::{process::ExitCode, time::Duration};

use clap::Parser;
use cli::config::parse_args;
use cli::parser_args::Args;
use cli::parser_args::RuleEnum::{BB, GOL, Langton};
use projekt_1::proj_core::automata::bb::{BBCell, BBRule};
use projekt_1::proj_core::automata::gol::{GOLCell, GOLRule};
use projekt_1::proj_core::automata::langton::{LangtonCell, LangtonRule};
use projekt_1::proj_core::simulation::Simulation;
use projekt_1::proj_core::{Error, Grid, rule::Rule};
use tui::{app::App, cell_view::CellView};

fn main() -> ExitCode {
    let args = Args::parse();
    let result = match args.rule {
        BB => run::<BBCell, BBRule>(BBRule, &args),
        GOL => run::<GOLCell, GOLRule>(GOLRule, &args),
        Langton => run::<LangtonCell, LangtonRule>(LangtonRule, &args),
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run<C: CellView, R: Rule<C>>(rule: R, args: &Args) -> Result<(), Error> {
    let (grid_args, simulation_args) = parse_args::<C>(args)?;

    let (width, height, parsed_grid, edge_mode) = grid_args.into_tuple();
    let grid = Grid::new(width, height, parsed_grid, edge_mode)?;
    let simulation = Simulation::new(grid, rule);

    let (delay, steps) = simulation_args.into_tuple();
    let mut app = App::new(simulation, Duration::from_millis(delay), steps);
    ratatui::run(|terminal| app.run(terminal))
}
