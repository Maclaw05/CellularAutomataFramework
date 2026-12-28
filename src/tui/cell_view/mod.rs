mod bb;
mod gol;
mod langton;

use cellular_automata_framework::proj_core::cell::Cell;
use ratatui::style::Style;

pub trait CellView: Cell {
    fn symbol(&self) -> char {
        self.convert_to_char()
    }

    fn style(&self) -> Style {
        Style::new()
    }
}
