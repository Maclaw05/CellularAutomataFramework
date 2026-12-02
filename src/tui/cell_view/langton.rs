use projekt_1::proj_core::{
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

    fn ants(colour: Colour, directions: &[Direction]) -> LangtonCell {
        LangtonCell::Ants(colour, directions.iter().copied().collect::<BTreeSet<_>>())
    }

    #[test]
    fn single_ant_points_where_it_faces() {
        let arrows = [
            (Direction::Up, '▲'),
            (Direction::Right, '►'),
            (Direction::Down, '▼'),
            (Direction::Left, '◄'),
        ];

        for (direction, arrow) in arrows {
            assert_eq!(ants(Colour::White, &[direction]).symbol(), arrow);
            assert_eq!(ants(Colour::Black, &[direction]).symbol(), arrow);
        }
    }

    #[test]
    fn several_ants_show_their_count() {
        let cell = ants(
            Colour::White,
            &[Direction::Up, Direction::Left, Direction::Down],
        );

        assert_eq!(cell.symbol(), '3');
    }

    #[test]
    fn background_under_an_ant_shows_the_cell_colour() {
        let on_white = ants(Colour::White, &[Direction::Up]).style();
        let on_black = ants(Colour::Black, &[Direction::Up]).style();

        assert_eq!(on_white.bg, None);
        assert_eq!(on_black.bg, Some(Color::Gray));
        assert_eq!(on_white.fg, on_black.fg);
    }

    #[test]
    fn white_and_black_look_different() {
        let white = LangtonCell::NoAnt(Colour::White);
        let black = LangtonCell::NoAnt(Colour::Black);

        assert_ne!(white.symbol(), black.symbol());
        assert_ne!(white.style(), black.style());
    }
}
