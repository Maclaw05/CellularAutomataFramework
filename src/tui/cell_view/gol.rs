use projekt_1::proj_core::automata::gol::GOLCell;
use ratatui::style::{Color, Style};

use super::CellView;

impl CellView for GOLCell {
    fn symbol(&self) -> char {
        match self {
            GOLCell::Alive => '█',
            GOLCell::Dead => '·',
        }
    }

    fn style(&self) -> Style {
        match self {
            GOLCell::Alive => Style::new().fg(Color::LightGreen),
            GOLCell::Dead => Style::new().fg(Color::DarkGray),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alive_and_dead_look_different() {
        assert_eq!(GOLCell::Alive.symbol(), '█');
        assert_eq!(GOLCell::Dead.symbol(), '·');
        assert_ne!(GOLCell::Alive.style(), GOLCell::Dead.style());
    }
}
