use cellular_automata_framework::proj_core::{Grid, Position};
use ratatui::{
    buffer::Buffer,
    layout::{Constraint::Length, Rect},
    style::Stylize,
    symbols::border,
    widgets::{Block, StatefulWidget, Widget},
};

use crate::tui::cell_view::CellView;

pub struct GridView<'a, C: CellView> {
    grid: &'a Grid<C>,
}

impl<'a, C: CellView> GridView<'a, C> {
    pub fn new(grid: &'a Grid<C>) -> Self {
        Self { grid }
    }
}

#[derive(Default)]
pub struct GridViewState {
    cells_area: Rect,
}

impl GridViewState {
    /// The grid position drawn at the terminal cell (`column`, `row`),
    /// `None` outside the visible cells. The inverse of `screen_position`.
    pub fn cell_at(&self, column: u16, row: u16) -> Option<Position> {
        let area = self.cells_area;
        let col = column.checked_sub(area.x).filter(|&col| col < area.width)?;
        let row = row.checked_sub(area.y).filter(|&row| row < area.height)?;
        Some(Position::new(i64::from(row), i64::from(col)))
    }
}

impl<C: CellView> StatefulWidget for GridView<'_, C> {
    type State = GridViewState;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        let (width, height) = (self.grid.width(), self.grid.height());
        let block = Block::bordered()
            .title(format!(" Grid {width}x{height} ").bold())
            .border_set(border::ROUNDED);
        let cells_area = block
            .inner(area)
            .centered(Length(to_u16(width)), Length(to_u16(height)));
        block.render(area, buf);

        render_cells(self.grid, cells_area, buf);
        state.cells_area = cells_area;
    }
}

fn render_cells<C: CellView>(grid: &Grid<C>, area: Rect, buf: &mut Buffer) {
    for (pos, cell) in grid.iter() {
        let Some((x, y)) = screen_position(area, pos) else {
            continue;
        };
        if let Some(target) = buf.cell_mut((x, y)) {
            target.set_char(cell.symbol()).set_style(cell.style());
        }
    }
}

/// Terminal coordinates of a grid position, `None` when it falls outside `area`
fn screen_position(area: Rect, pos: Position) -> Option<(u16, u16)> {
    let (row, col) = pos.get_value();
    let x = u16::try_from(col).ok().filter(|&x| x < area.width)?;
    let y = u16::try_from(row).ok().filter(|&y| y < area.height)?;
    Some((area.x + x, area.y + y))
}

fn to_u16(value: usize) -> u16 {
    value.min(usize::from(u16::MAX)) as u16
}

#[cfg(test)]
mod tests {
    use super::*;
    use cellular_automata_framework::{
        formats::text::parse_text,
        proj_core::{EdgeMode, automata::gol::GOLCell},
    };

    /// Draws a glider on a 15x7 screen
    fn render() -> (Vec<String>, GridViewState) {
        let glider = parse_text(".#.\n..#\n###\n").unwrap();
        let grid = Grid::<GOLCell>::new(3, 3, Some(glider), EdgeMode::Dead).unwrap();
        let area = Rect::new(0, 0, 15, 7);
        let mut buf = Buffer::empty(area);
        let mut state = GridViewState::default();

        GridView::new(&grid).render(area, &mut buf, &mut state);

        let lines = (0..area.height)
            .map(|y| (0..area.width).map(|x| buf[(x, y)].symbol()).collect())
            .collect();
        (lines, state)
    }

    #[test]
    fn draws_the_cells_in_the_middle_of_the_frame() {
        let (lines, _) = render();

        assert!(lines[0].contains("Grid 3x3"));
        assert_eq!(lines[2], "│     ·█·     │");
        assert_eq!(lines[3], "│     ··█     │");
        assert_eq!(lines[4], "│     ███     │");
    }

    #[test]
    fn cell_at_finds_the_drawn_cell() {
        let (_, state) = render();

        assert_eq!(state.cell_at(6, 2), Some(Position::new(0, 0)));
        assert_eq!(state.cell_at(8, 4), Some(Position::new(2, 2)));
        assert_eq!(state.cell_at(5, 2), None);
    }
}
