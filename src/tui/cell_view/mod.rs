mod bb;
mod gol;
mod langton;

use projekt_1::proj_core::cell::Cell;
use ratatui::style::Style;

/// How a single cell is drawn in the TUI: one terminal character with a style.
///
/// The defaults draw the same character as `Display` for `Grid`, without colours,
/// so an automaton only overrides what should look different.
pub trait CellView: Cell {
    fn symbol(&self) -> char {
        self.convert_to_char()
    }

    fn style(&self) -> Style {
        Style::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::{Rng, distr::Distribution};

    /// A cell type without its own look, to check the defaults
    #[derive(Clone, PartialEq, Default)]
    struct PlainCell;

    impl Distribution<PlainCell> for PlainCell {
        fn sample<R: Rng + ?Sized>(&self, _rng: &mut R) -> PlainCell {
            PlainCell
        }
    }

    impl Cell for PlainCell {
        fn convert_from_char(_c: char) -> Option<Self> {
            Some(PlainCell)
        }

        fn convert_to_char(&self) -> char {
            'x'
        }

        fn next_state(&self) -> Self {
            PlainCell
        }
    }

    impl CellView for PlainCell {}

    #[test]
    fn default_look_uses_the_pattern_file_character() {
        assert_eq!(PlainCell.symbol(), 'x');
        assert_eq!(PlainCell.style(), Style::new());
    }
}
