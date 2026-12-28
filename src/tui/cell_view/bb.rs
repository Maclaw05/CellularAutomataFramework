use cellular_automata_framework::proj_core::automata::bb::BBCell;
use ratatui::style::{Color, Style};

use super::CellView;

impl CellView for BBCell {
    fn symbol(&self) -> char {
        match self {
            BBCell::On => '█',
            BBCell::Dying => '▒',
            BBCell::Off => '·',
        }
    }

    fn style(&self) -> Style {
        match self {
            BBCell::On => Style::new().fg(Color::LightCyan),
            BBCell::Dying => Style::new().fg(Color::Blue),
            BBCell::Off => Style::new().fg(Color::DarkGray),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn symbols() {
        assert_eq!(BBCell::On.symbol(), '█');
        assert_eq!(BBCell::Dying.symbol(), '▒');
        assert_eq!(BBCell::Off.symbol(), '·');
    }
}
