use crate::proj_core::{cell::Cell, neighbourhood::Neighbourhood};

pub trait Rule<C: Cell> {
    fn get_next_state(&self, cell: &C, neighbours: &[&C]) -> C;
    fn get_neighbourhood(&self) -> Neighbourhood;
}
