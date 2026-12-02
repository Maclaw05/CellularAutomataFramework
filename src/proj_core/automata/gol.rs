use rand::{Rng, RngExt, distr::Distribution};

use crate::proj_core::{cell::Cell, neighbourhood::Neighbourhood, rule::Rule};

pub struct GOLRule;

impl Rule<GOLCell> for GOLRule {
    fn get_next_state(&self, cell: &GOLCell, neighbours: &[&GOLCell]) -> GOLCell {
        let alive_count = neighbours
            .iter()
            .filter(|c| matches!(c, GOLCell::Alive))
            .count();

        match cell {
            GOLCell::Alive => {
                if alive_count == 2 || alive_count == 3 {
                    return GOLCell::Alive;
                }
                GOLCell::Dead
            }
            GOLCell::Dead => {
                if alive_count == 3 {
                    return GOLCell::Alive;
                }
                GOLCell::Dead
            }
        }
    }

    fn get_neighbourhood(&self) -> Neighbourhood {
        Neighbourhood::Moore
    }
}

#[derive(Default, PartialEq, Clone)]
pub enum GOLCell {
    Alive,
    #[default]
    Dead,
}

impl Distribution<GOLCell> for GOLCell {
    fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> GOLCell {
        match rng.random_range(0..=1) {
            0 => GOLCell::Alive,
            _ => GOLCell::Dead,
        }
    }
}

impl Cell for GOLCell {
    fn convert_from_char(c: char) -> Option<Self> {
        match c {
            '.' => Some(Self::Dead),
            '#' => Some(Self::Alive),
            _ => None,
        }
    }
    fn convert_to_char(&self) -> char {
        match self {
            Self::Alive => '#',
            Self::Dead => '.',
        }
    }

    fn next_state(&self) -> Self {
        match self {
            Self::Dead => Self::Alive,
            Self::Alive => Self::Dead,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rule() {
        let (alive, dead) = (GOLCell::Alive, GOLCell::Dead);

        assert!(GOLRule.get_next_state(&dead, &[&alive, &alive, &alive]) == alive);
        assert!(GOLRule.get_next_state(&alive, &[&alive, &alive]) == alive);
        assert!(GOLRule.get_next_state(&alive, &[&alive]) == dead);
    }
}
