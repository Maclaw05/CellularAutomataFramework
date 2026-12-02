use rand::{Rng, RngExt, distr::Distribution};

use crate::proj_core::{cell::Cell, neighbourhood::Neighbourhood, rule::Rule};

pub struct BBRule;

impl Rule<BBCell> for BBRule {
    fn get_next_state(&self, cell: &BBCell, neighbours: &[&BBCell]) -> BBCell {
        match cell {
            BBCell::Off if count_on(neighbours) == 2 => BBCell::On,
            BBCell::Off => BBCell::Off,
            BBCell::On => BBCell::Dying,
            BBCell::Dying => BBCell::Off,
        }
    }

    fn get_neighbourhood(&self) -> Neighbourhood {
        Neighbourhood::Moore
    }
}

fn count_on(neighbours: &[&BBCell]) -> usize {
    neighbours
        .iter()
        .filter(|c| matches!(c, BBCell::On))
        .count()
}

#[derive(Debug, Default, PartialEq, Clone, Copy)]
pub enum BBCell {
    On,
    #[default]
    Off,
    Dying,
}

impl Distribution<BBCell> for BBCell {
    fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> BBCell {
        match rng.random_range(0..=2) {
            0 => BBCell::On,
            1 => BBCell::Off,
            _ => BBCell::Dying,
        }
    }
}

impl Cell for BBCell {
    fn convert_from_char(c: char) -> Option<Self> {
        match c {
            '.' => Some(Self::Off),
            '#' => Some(Self::On),
            'o' => Some(Self::Dying),
            _ => None,
        }
    }

    fn convert_to_char(&self) -> char {
        match self {
            Self::On => '#',
            Self::Off => '.',
            Self::Dying => 'o',
        }
    }

    fn next_state(&self) -> Self {
        match self {
            Self::Off => Self::On,
            Self::On => Self::Dying,
            Self::Dying => Self::Off,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rule() {
        let (on, off, dying) = (BBCell::On, BBCell::Off, BBCell::Dying);

        assert_eq!(BBRule.get_next_state(&off, &[&on, &on]), on);
        assert_eq!(BBRule.get_next_state(&off, &[&on, &dying]), off);
        assert_eq!(BBRule.get_next_state(&on, &[]), dying);
        assert_eq!(BBRule.get_next_state(&dying, &[]), off);
    }
}
