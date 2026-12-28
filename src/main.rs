mod cli;
mod tui;

use std::{process::ExitCode, time::Duration};

use cellular_automata_framework::formats::parse_file;
use cellular_automata_framework::proj_core::automata::bb::{BBCell, BBRule};
use cellular_automata_framework::proj_core::automata::gol::{GOLCell, GOLRule};
use cellular_automata_framework::proj_core::automata::langton::{LangtonCell, LangtonRule};
use cellular_automata_framework::proj_core::simulation::Simulation;
use cellular_automata_framework::proj_core::{Error, Grid, rule::Rule};
use clap::Parser;
use cli::Args;
use cli::RuleEnum::{BB, GOL, Langton};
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
    let rule_name = args.rule.to_string();
    let pattern = args
        .file_path
        .as_deref()
        .map(|path| parse_file::<C>(path, &rule_name))
        .transpose()?;
    let grid = Grid::new(args.width, args.height, pattern, args.edge_mode.into())?;
    let simulation = Simulation::new(grid, rule);

    let delay = Duration::from_millis(args.delay);
    let mut app = App::new(simulation, delay, args.steps, rule_name);
    ratatui::run(|terminal| app.run(terminal))
}
