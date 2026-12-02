use projekt_1::proj_core::{Grid, Position};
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
    u16::try_from(value).unwrap_or(u16::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use projekt_1::{
        parsing::parser::parse_text,
        proj_core::{EdgeMode, automata::gol::GOLCell},
    };

    fn glider_grid(width: usize, height: usize) -> Grid<GOLCell> {
        let pattern = parse_text(".#.\n..#\n###\n").unwrap();
        Grid::new(width, height, Some(pattern), EdgeMode::Dead).unwrap()
    }

    /// Renders the panel and returns the screen lines and the recorded state
    fn render(grid: &Grid<GOLCell>, width: u16, height: u16) -> (Vec<String>, GridViewState) {
        let area = Rect::new(0, 0, width, height);
        let mut buf = Buffer::empty(area);
        let mut state = GridViewState::default();
        GridView::new(grid).render(area, &mut buf, &mut state);
        let lines = (0..height)
            .map(|y| (0..width).map(|x| buf[(x, y)].symbol()).collect())
            .collect();
        (lines, state)
    }

    /// The part of `lines` inside `area`
    fn cut(lines: &[String], area: Rect) -> Vec<String> {
        lines[area.y as usize..area.bottom() as usize]
            .iter()
            .map(|line| {
                line.chars()
                    .skip(area.x as usize)
                    .take(area.width as usize)
                    .collect()
            })
            .collect()
    }

    #[test]
    fn cells_are_centred_inside_the_frame() {
        let (lines, state) = render(&glider_grid(3, 3), 9, 7);

        assert_eq!(state.cells_area, Rect::new(3, 2, 3, 3));
        assert_eq!(cut(&lines, state.cells_area), ["·█·", "··█", "███"]);
    }

    #[test]
    fn grid_larger_than_the_frame_is_cut_off() {
        let (lines, state) = render(&glider_grid(5, 5), 5, 4);

        assert_eq!(state.cells_area, Rect::new(1, 1, 3, 2));
        assert_eq!(cut(&lines, state.cells_area), ["···", "··█"]);
    }

    #[test]
    fn title_shows_the_grid_size() {
        let (lines, _) = render(&glider_grid(3, 3), 20, 5);

        assert!(lines[0].contains("Grid 3x3"));
    }

    #[test]
    fn cell_at_is_the_inverse_of_screen_position() {
        let (_, state) = render(&glider_grid(3, 3), 9, 7);

        for row in 0..3 {
            for col in 0..3 {
                let pos = Position::new(row, col);
                let (x, y) = screen_position(state.cells_area, pos).unwrap();
                assert_eq!(state.cell_at(x, y), Some(pos));
            }
        }
    }

    #[test]
    fn cell_at_outside_the_cells_is_none() {
        let (_, state) = render(&glider_grid(3, 3), 9, 7);
        let Rect {
            x,
            y,
            width,
            height,
        } = state.cells_area;

        assert_eq!(state.cell_at(x - 1, y), None);
        assert_eq!(state.cell_at(x, y - 1), None);
        assert_eq!(state.cell_at(x + width, y), None);
        assert_eq!(state.cell_at(x, y + height), None);
        assert_eq!(state.cell_at(0, 0), None);
    }

    #[test]
    fn screen_position_is_shifted_by_the_area_origin() {
        let area = Rect::new(4, 2, 10, 10);

        assert_eq!(screen_position(area, Position::new(1, 3)), Some((7, 3)));
        assert_eq!(screen_position(area, Position::new(10, 0)), None);
        assert_eq!(screen_position(area, Position::new(0, -1)), None);
    }
}
