use projekt_1::proj_core::automata::bb::BBCell;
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
    fn all_states_look_different() {
        let states = [BBCell::On, BBCell::Dying, BBCell::Off];

        for (i, a) in states.iter().enumerate() {
            for b in &states[i + 1..] {
                assert_ne!(a.symbol(), b.symbol());
                assert_ne!(a.style(), b.style());
            }
        }
    }
}
