use rand::distr::Distribution;

pub trait Cell: Clone + PartialEq + Default + Distribution<Self> {
    fn convert_from_char(c: char) -> Option<Self>;
    fn convert_to_char(&self) -> char;
    fn next_state(&self) -> Self;
}
