use std::{fmt, path::PathBuf};

use cellular_automata_framework::proj_core::EdgeMode;
use clap::{Parser, ValueEnum};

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
    #[arg(long, default_value_t = 90)]
    pub width: usize,

    /// Grid height
    #[arg(long, default_value_t = 25)]
    pub height: usize,

    /// What lies beyond the edges of the grid
    #[arg(short, long, value_enum, default_value_t = EdgeModeEnum::Dead)]
    pub edge_mode: EdgeModeEnum,

    /// Number of generations to simulate
    #[arg(short, long, default_value_t = 1000)]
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

impl fmt::Display for RuleEnum {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            RuleEnum::BB => "bb",
            RuleEnum::GOL => "gol",
            RuleEnum::Langton => "langton",
        };
        write!(f, "{name}")
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rule_names_are_the_ones_rule_takes() {
        for rule in RuleEnum::value_variants() {
            let name = rule.to_string();

            assert_eq!(rule.to_possible_value().unwrap().get_name(), name);
            assert_eq!(RuleEnum::from_str(&name, false), Ok(*rule));
        }
    }
}
