use std::path::PathBuf;

use clap::{Parser, ValueEnum};
use projekt_1::proj_core::EdgeMode;

/// Cellular automata simulator
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct Args {
    /// Rule of the automaton
    #[arg(short, long, value_enum)]
    pub rule: RuleEnum,

    /// Pattern file placed in the middle of the grid; without it the grid is filled randomly
    #[arg(short, long)]
    pub file_path: Option<PathBuf>,

    /// Grid width
    #[arg(long, default_value_t = 180)]
    pub width: usize,

    /// Grid height
    #[arg(long, default_value_t = 50)]
    pub height: usize,

    /// What lies beyond the edges of the grid
    #[arg(short, long, value_enum, default_value_t = EdgeModeEnum::Dead)]
    pub edge_mode: EdgeModeEnum,

    /// Number of generations to simulate
    #[arg(short, long, default_value_t = 100)]
    pub steps: u64,

    /// Delay between frames in milliseconds
    #[arg(short, long, default_value_t = 500)]
    pub delay: u64,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, ValueEnum)]
pub enum RuleEnum {
    BB,
    GOL,
    Langton,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, ValueEnum)]
pub enum EdgeModeEnum {
    Dead,
    Wrap,
}

impl From<EdgeModeEnum> for EdgeMode {
    fn from(edge_mode: EdgeModeEnum) -> Self {
        match edge_mode {
            EdgeModeEnum::Dead => EdgeMode::Dead,
            EdgeModeEnum::Wrap => EdgeMode::Wrap,
        }
    }
}
