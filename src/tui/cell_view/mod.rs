mod bb;
mod gol;
mod langton;

use projekt_1::proj_core::cell::Cell;
use ratatui::style::Style;

pub trait CellView: Cell {
    fn symbol(&self) -> char {
        self.convert_to_char()
    }

    fn style(&self) -> Style {
        Style::new()
    }
}
