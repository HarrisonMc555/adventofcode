use crate::days::{Day, Debug, Example, IResult, Part};
use array2d::Array2D;
use itertools::Itertools;
use nom::character::complete::{anychar, multispace0, newline};
use nom::combinator::map_opt;
use nom::multi::{many1, separated_list1};
use nom::Parser;
use nom_supreme::ParserExt;

pub struct Day11;

impl Day for Day11 {
    fn number(&self) -> u32 {
        11
    }

    fn part1(&self, example: Example, _debug: Debug) -> String {
        let input = self.read_file(Part::Part1, example);
        let grid = parse_grid(&input).expect("Valid input");
        let galaxy_map = create_galaxy_map(&grid, BLANK_FACTOR_PART1);
        shortest_paths(&galaxy_map).sum::<usize>().to_string()
    }

    fn part2(&self, example: Example, _debug: Debug) -> String {
        let input = self.read_file(Part::Part2, example);
        let grid = parse_grid(&input).expect("Valid input");
        let galaxy_map = create_galaxy_map(&grid, BLANK_FACTOR_PART2);
        shortest_paths(&galaxy_map).sum::<usize>().to_string()
    }
}

const BLANK_FACTOR_PART1: usize = 2;
const BLANK_FACTOR_PART2: usize = 1_000_000;

type Grid = Array2D<Cell>;

#[derive(Debug, Hash, Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
enum Cell {
    Empty,
    Galaxy,
}

type Index = (usize, usize);

fn shortest_paths(indices: &[Index]) -> impl Iterator<Item = usize> + '_ {
    indices
        .iter()
        .copied()
        .tuple_combinations()
        .map(|(i1, i2)| distance_between(i1, i2))
}

fn distance_between((r1, c1): Index, (r2, c2): Index) -> usize {
    usize::abs_diff(r1, r2) + usize::abs_diff(c1, c2)
}

fn create_galaxy_map(grid: &Grid, blank_factor: usize) -> Vec<Index> {
    let blank_rows = get_empty_indices(grid.rows_iter());
    let blank_columns = get_empty_indices(grid.columns_iter());
    let num_blanks_before = |blanks: &[usize], i: usize| blanks.partition_point(|&b| b < i);
    let convert_index = |(row, column): Index| {
        (
            row + num_blanks_before(&blank_rows, row) * (blank_factor - 1),
            column + num_blanks_before(&blank_columns, column) * (blank_factor - 1),
        )
    };
    grid.enumerate_row_major()
        .filter(|(_, cell)| matches!(cell, Cell::Galaxy))
        .map(|(i, _)| convert_index(i))
        .collect()
}

fn get_empty_indices<I1, I2, T>(iters: I1) -> Vec<usize>
where
    I1: IntoIterator<Item = I2>,
    I2: IntoIterator<Item = T> + Clone,
    T: std::borrow::Borrow<Cell>,
{
    iters
        .into_iter()
        .enumerate()
        .filter(|(_, row)| is_empty(row.clone()))
        .map(|(i, _)| i)
        .collect()
}

fn is_empty<I, T>(iter: I) -> bool
where
    I: IntoIterator<Item = T>,
    T: std::borrow::Borrow<Cell>,
{
    iter.into_iter()
        .all(|cell| matches!(cell.borrow(), Cell::Empty))
}

impl Cell {
    pub fn from_char(c: char) -> Option<Self> {
        Some(match c {
            '.' => Self::Empty,
            '#' => Self::Galaxy,
            _ => return None,
        })
    }
}

fn parse_grid(input: &str) -> Result<Grid, String> {
    grid.terminated(multispace0)
        .all_consuming()
        .parse(input)
        .map(|(_, grid)| grid)
        .map_err(|e| e.to_string())
}

fn grid(i: &str) -> IResult<Grid> {
    separated_list1(newline, row)
        .map_res(|rows| Array2D::from_rows(&rows))
        .parse(i)
}

fn row(i: &str) -> IResult<Vec<Cell>> {
    many1(cell)(i)
}

fn cell(i: &str) -> IResult<Cell> {
    map_opt(anychar, Cell::from_char)(i)
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_examples_part1() {
        assert_eq!("374", Day11.part1(Example::Example, Debug::NotDebug));
    }

    #[test]
    fn test_real_part1() {
        assert_eq!("9947476", Day11.part1(Example::Real, Debug::NotDebug));
    }

    #[test]
    fn test_examples_part2() {
        let input = Day11.read_file(Part::Part1, Example::Example);
        let grid = parse_grid(&input).expect("Valid input");
        let galaxy_map_10 = create_galaxy_map(&grid, 10);
        assert_eq!(1030usize, shortest_paths(&galaxy_map_10).sum());
        let galaxy_map_100 = create_galaxy_map(&grid, 100);
        assert_eq!(8410usize, shortest_paths(&galaxy_map_100).sum());
    }

    #[test]
    fn test_real_part2() {
        assert_eq!("519939907614", Day11.part2(Example::Real, Debug::NotDebug));
    }
}
