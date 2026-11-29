mod cli;

use std::{process::ExitCode, thread, time::Duration};

use clap::Parser;
use cli::parser_args::Args;
use cli::parser_args::RuleEnum::{BB, GOL, Langton};
use projekt_1::proj_core::automata::bb::{BBCell, BBRule};
use projekt_1::proj_core::automata::gol::{GOLCell, GOLRule};
use projekt_1::proj_core::automata::langton::{LangtonCell, LangtonRule};
use projekt_1::proj_core::simulation::Simulation;
use projekt_1::proj_core::{Error, Grid};
use projekt_1::proj_core::{cell::Cell, rule::Rule};

use crate::cli::config::parse_args;

/// ANSI escape codes: clear the screen and move the cursor to the top-left corner
const CLEAR_SCREEN: &str = "\x1B[2J\x1B[H";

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

fn run<C: Cell, R: Rule<C>>(rule: R, args: &Args) -> Result<(), Error> {
    let (grid_args, simulation_args) = parse_args::<C>(args)?;

    let (width, height, parsed_grid, edge_mode) = grid_args.into_tuple();
    let grid = Grid::new(width, height, parsed_grid, edge_mode)?;
    let mut simulation = Simulation::new(grid, rule);

    let (delay, steps) = simulation_args.into_tuple();
    main_loop(&mut simulation, steps, Duration::from_millis(delay))
}

fn main_loop<C: Cell, R: Rule<C>>(
    simulation: &mut Simulation<C, R>,
    steps: u64,
    delay: Duration,
) -> Result<(), Error> {
    print_frame(simulation);
    for _ in 0..steps {
        thread::sleep(delay);
        simulation.step()?;
        print_frame(simulation);
    }
    Ok(())
}

fn print_frame<C: Cell, R: Rule<C>>(simulation: &Simulation<C, R>) {
    print!("{CLEAR_SCREEN}{}", simulation.grid());
    println!("Generation: {}", simulation.generation_count());
}
