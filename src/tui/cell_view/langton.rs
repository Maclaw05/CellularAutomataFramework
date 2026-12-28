use cellular_automata_framework::proj_core::{
    automata::langton::{Colour, Direction, LangtonCell},
    cell::Cell,
};
use ratatui::style::{Color, Modifier, Style};

use super::CellView;

impl CellView for LangtonCell {
    /// A single ant points where it faces; several ants in one cell show their count
    fn symbol(&self) -> char {
        match self {
            LangtonCell::NoAnt(Colour::White) => '·',
            LangtonCell::NoAnt(Colour::Black) => '█',
            LangtonCell::Ants(_, ants) => match ants.first() {
                Some(&direction) if ants.len() == 1 => ant_arrow(direction),
                _ => self.convert_to_char(),
            },
        }
    }

    /// The background under an ant shows the colour of the cell it stands on
    fn style(&self) -> Style {
        let ant = Style::new()
            .fg(Color::LightMagenta)
            .add_modifier(Modifier::BOLD);
        match self {
            LangtonCell::NoAnt(Colour::White) => Style::new().fg(Color::DarkGray),
            LangtonCell::NoAnt(Colour::Black) => Style::new().fg(Color::Gray),
            LangtonCell::Ants(Colour::White, _) => ant,
            LangtonCell::Ants(Colour::Black, _) => ant.bg(Color::Gray),
        }
    }
}

fn ant_arrow(direction: Direction) -> char {
    match direction {
        Direction::Up => '▲',
        Direction::Right => '►',
        Direction::Down => '▼',
        Direction::Left => '◄',
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    #[test]
    fn symbols() {
        let two_ants = BTreeSet::from([Direction::Up, Direction::Down]);

        assert_eq!(LangtonCell::NoAnt(Colour::White).symbol(), '·');
        assert_eq!(LangtonCell::NoAnt(Colour::Black).symbol(), '█');
        assert_eq!(LangtonCell::convert_from_char('>').unwrap().symbol(), '►');
        assert_eq!(LangtonCell::Ants(Colour::White, two_ants).symbol(), '2');
    }
}
