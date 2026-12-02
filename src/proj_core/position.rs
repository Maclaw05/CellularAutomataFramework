#[derive(Default, PartialEq, Clone, Copy, Debug)]
pub struct Position {
    row: i64,
    col: i64,
}

impl Position {
    pub fn get_value(&self) -> (i64, i64) {
        (self.row, self.col)
    }

    pub const fn new(row: i64, col: i64) -> Self {
        Self { row, col }
    }

    pub fn wrap(&self, width: usize, height: usize) -> Self {
        Self {
            row: self.row.rem_euclid(height as i64),
            col: self.col.rem_euclid(width as i64),
        }
    }
}

impl std::fmt::Display for Position {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "(row {}, col {})", self.row, self.col)
    }
}

impl std::ops::Add for Position {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Position {
            row: self.row + rhs.row,
            col: self.col + rhs.col,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrap_goes_around_the_grid() {
        assert_eq!(Position::new(-1, 3).wrap(3, 2), Position::new(1, 0));
    }
}
