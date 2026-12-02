use crate::proj_core::cell::Cell;

pub struct Pattern<C: Cell> {
    width: usize,
    height: usize,
    cells: Vec<C>,
}

impl<C: Cell> Pattern<C> {
    pub(crate) fn new(width: usize, height: usize, cells: Vec<C>) -> Self {
        Self {
            width,
            height,
            cells,
        }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn into_cells(self) -> Vec<C> {
        self.cells
    }
}
