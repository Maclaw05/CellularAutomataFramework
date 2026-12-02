use crate::proj_core::Position;

pub enum Neighbourhood {
    Moore,
    VonNeumann,
}

const MOORE: [Position; 8] = [
    Position::new(-1, 0),
    Position::new(-1, 1),
    Position::new(0, 1),
    Position::new(1, 1),
    Position::new(1, 0),
    Position::new(1, -1),
    Position::new(0, -1),
    Position::new(-1, -1),
];
const VON_NEUMANN: [Position; 4] = [
    Position::new(-1, 0),
    Position::new(0, 1),
    Position::new(1, 0),
    Position::new(0, -1),
];

impl Neighbourhood {
    /// Kolejność: od północy zgodnie z ruchem wskazówek zegara
    /// - Moore: N, NE, E, SE, S, SW, W, NW
    /// - von Neumann: N, E, S, W
    pub fn get_neighbours_positions(&self, pos: Position) -> Vec<Position> {
        self.offsets()
            .iter()
            .map(|&pos_diff| pos_diff + pos)
            .collect()
    }

    fn offsets(&self) -> &'static [Position] {
        match self {
            Neighbourhood::Moore => &MOORE,
            Neighbourhood::VonNeumann => &VON_NEUMANN,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neighbours_start_north_and_go_clockwise() {
        let pos = Position::new(5, 5);
        let von_neumann = [
            Position::new(4, 5),
            Position::new(5, 6),
            Position::new(6, 5),
            Position::new(5, 4),
        ];

        assert_eq!(
            Neighbourhood::VonNeumann.get_neighbours_positions(pos),
            von_neumann
        );
        assert_eq!(Neighbourhood::Moore.get_neighbours_positions(pos).len(), 8);
    }
}
