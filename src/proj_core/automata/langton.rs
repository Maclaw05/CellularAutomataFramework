use std::collections::BTreeSet;

use rand::{Rng, RngExt, distr::Distribution};

use crate::proj_core::{cell::Cell, neighbourhood::Neighbourhood, rule::Rule};

pub struct LangtonRule;

impl Rule<LangtonCell> for LangtonRule {
    fn get_next_state(&self, cell: &LangtonCell, neighbours: &[&LangtonCell]) -> LangtonCell {
        let colour = match cell {
            LangtonCell::NoAnt(colour) => *colour,
            LangtonCell::Ants(colour, _) => colour.flipped(),
        };
        let ants = incoming_ants(neighbours);
        if ants.is_empty() {
            LangtonCell::NoAnt(colour)
        } else {
            LangtonCell::Ants(colour, ants)
        }
    }

    fn get_neighbourhood(&self) -> Neighbourhood {
        Neighbourhood::VonNeumann
    }
}

const NEIGHBOUR_SIDES: [Direction; 4] = [
    Direction::Up,
    Direction::Right,
    Direction::Down,
    Direction::Left,
];

fn incoming_ants(neighbours: &[&LangtonCell]) -> BTreeSet<Direction> {
    NEIGHBOUR_SIDES
        .iter()
        .zip(neighbours)
        .filter_map(|(&side, neighbour)| match neighbour {
            LangtonCell::Ants(colour, ants) => {
                let towards_me = side.opposite();
                ants.iter()
                    .any(|ant| ant.turn(*colour) == towards_me)
                    .then_some(towards_me)
            }
            LangtonCell::NoAnt(_) => None,
        })
        .collect()
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Colour {
    White,
    Black,
}

impl Colour {
    fn flipped(self) -> Self {
        match self {
            Colour::White => Colour::Black,
            Colour::Black => Colour::White,
        }
    }
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub enum Direction {
    Up,
    Right,
    Down,
    Left,
}

impl Direction {
    fn turn(self, colour: Colour) -> Self {
        match colour {
            Colour::White => self.turn_right(),
            Colour::Black => self.turn_left(),
        }
    }

    fn turn_right(self) -> Self {
        match self {
            Direction::Up => Direction::Right,
            Direction::Right => Direction::Down,
            Direction::Down => Direction::Left,
            Direction::Left => Direction::Up,
        }
    }

    fn turn_left(self) -> Self {
        match self {
            Direction::Up => Direction::Left,
            Direction::Left => Direction::Down,
            Direction::Down => Direction::Right,
            Direction::Right => Direction::Up,
        }
    }

    fn opposite(self) -> Self {
        self.turn_right().turn_right()
    }
}

#[derive(Debug, PartialEq, Clone)]
pub enum LangtonCell {
    NoAnt(Colour),
    Ants(Colour, BTreeSet<Direction>),
}

impl LangtonCell {
    fn single_ant(colour: Colour, direction: Direction) -> Self {
        LangtonCell::Ants(colour, BTreeSet::from([direction]))
    }
}

impl Default for LangtonCell {
    fn default() -> Self {
        LangtonCell::NoAnt(Colour::White)
    }
}

impl Distribution<LangtonCell> for LangtonCell {
    fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> LangtonCell {
        let colour = match rng.random_range(0..=1) {
            0 => Colour::White,
            _ => Colour::Black,
        };
        let ants: BTreeSet<Direction> = NEIGHBOUR_SIDES
            .into_iter()
            .filter(|_| rng.random_bool(0.5))
            .collect();

        if ants.is_empty() {
            LangtonCell::NoAnt(colour)
        } else {
            LangtonCell::Ants(colour, ants)
        }
    }
}

impl Cell for LangtonCell {
    fn convert_from_char(c: char) -> Option<Self> {
        match c {
            '.' => Some(Self::NoAnt(Colour::White)),
            '#' => Some(Self::NoAnt(Colour::Black)),
            '^' => Some(Self::single_ant(Colour::White, Direction::Up)),
            '>' => Some(Self::single_ant(Colour::White, Direction::Right)),
            'v' => Some(Self::single_ant(Colour::White, Direction::Down)),
            '<' => Some(Self::single_ant(Colour::White, Direction::Left)),
            'N' => Some(Self::single_ant(Colour::Black, Direction::Up)),
            'E' => Some(Self::single_ant(Colour::Black, Direction::Right)),
            'S' => Some(Self::single_ant(Colour::Black, Direction::Down)),
            'W' => Some(Self::single_ant(Colour::Black, Direction::Left)),
            _ => None,
        }
    }

    fn convert_to_char(&self) -> char {
        match self {
            Self::NoAnt(Colour::White) => '.',
            Self::NoAnt(Colour::Black) => '#',
            Self::Ants(colour, ants) => match ants.first() {
                Some(&direction) if ants.len() == 1 => ant_symbol(*colour, direction),
                _ => ant_count_symbol(ants.len()),
            },
        }
    }

    /// Follows the pattern-file symbols: `.` `#` `^` `>` `v` `<` `N` `E` `S` `W`
    fn next_state(&self) -> Self {
        match self {
            Self::NoAnt(Colour::White) => Self::NoAnt(Colour::Black),
            Self::NoAnt(Colour::Black) => Self::single_ant(Colour::White, Direction::Up),
            Self::Ants(colour, ants) => match ants.first() {
                Some(&direction) if ants.len() == 1 => next_single_ant(*colour, direction),
                _ => Self::NoAnt(*colour),
            },
        }
    }
}

fn next_single_ant(colour: Colour, direction: Direction) -> LangtonCell {
    match (colour, direction) {
        (Colour::White, Direction::Left) => LangtonCell::single_ant(Colour::Black, Direction::Up),
        (Colour::Black, Direction::Left) => LangtonCell::NoAnt(Colour::White),
        (colour, direction) => LangtonCell::single_ant(colour, direction.turn_right()),
    }
}

fn ant_symbol(colour: Colour, direction: Direction) -> char {
    match (colour, direction) {
        (Colour::White, Direction::Up) => '^',
        (Colour::White, Direction::Right) => '>',
        (Colour::White, Direction::Down) => 'v',
        (Colour::White, Direction::Left) => '<',
        (Colour::Black, Direction::Up) => 'N',
        (Colour::Black, Direction::Right) => 'E',
        (Colour::Black, Direction::Down) => 'S',
        (Colour::Black, Direction::Left) => 'W',
    }
}

fn ant_count_symbol(count: usize) -> char {
    match count {
        2 => '2',
        3 => '3',
        4 => '4',
        _ => '?',
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn next_variant_follows_the_pattern_file_symbols() {
        let mut cell = LangtonCell::default();
        let mut symbols = String::new();
        for _ in 0..10 {
            symbols.push(cell.convert_to_char());
            cell = cell.next_state();
        }

        assert_eq!(symbols, ".#^>v<NESW");
        assert_eq!(cell, LangtonCell::default());
    }

    #[test]
    fn next_variant_of_several_ants_keeps_only_the_colour() {
        let cell = LangtonCell::Ants(
            Colour::Black,
            BTreeSet::from([Direction::Up, Direction::Down]),
        );

        assert_eq!(cell.next_state(), LangtonCell::NoAnt(Colour::Black));
    }
}
