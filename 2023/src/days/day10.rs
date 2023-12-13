use crate::days::{Day, Debug, Example, IResult, Part};
use crate::{debug_print, debug_println};
use anyhow::{anyhow, Result};
use array2d::Array2D;
use enum_ordinalize::Ordinalize;
use nom::character::complete::{anychar, multispace0, newline};
use nom::combinator::map_opt;
use nom::multi::{many1, separated_list1};
use nom::Parser;
use nom_supreme::ParserExt;
use std::collections::{HashSet, VecDeque};

pub struct Day10;

impl Day for Day10 {
    fn number(&self) -> u32 {
        10
    }

    fn part1(&self, example: Example, debug: Debug) -> String {
        let input = self.read_file(Part::Part1, example);
        let grid = parse_grid(&input).unwrap();
        let runner = Runner { debug };
        let path_len = runner.path_len(&grid).unwrap();
        (path_len / 2).to_string()
    }

    fn part2(&self, example: Example, debug: Debug) -> String {
        let input = self.read_file(Part::Part2, example);
        let grid = parse_grid(&input).unwrap();
        let runner = Runner { debug };
        runner.contained_area(&grid).unwrap().to_string()
    }
}

struct Runner {
    debug: Debug,
}

type Grid = Array2D<Cell>;

#[derive(Debug, Hash, Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
enum Cell {
    Ground,
    Start,
    Pipe(Direction, Direction),
}

#[derive(Debug, Ordinalize, Hash, Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
enum Direction {
    North,
    East,
    South,
    West,
}

#[derive(Debug, Hash, Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
enum Marker {
    Empty,
    Path,
    Inside,
    Outside,
}

type Position = (usize, usize);

impl Runner {
    pub fn path_len(&self, grid: &Grid) -> Result<usize> {
        debug_println!(self.debug, "Find path length for grid:");
        self.debug_print_grid(grid);
        let starting_positions = grid
            .enumerate_row_major()
            .filter(|(_, cell)| matches!(cell, Cell::Start))
            .map(|(index, _)| index)
            .collect::<Vec<_>>();
        let starting_position = match &starting_positions[..] {
            [] => return Err(anyhow!("No starting position found")),
            [position] => *position,
            _ => return Err(anyhow!("Multiple starting positions")),
        };
        let mut current_position = match &self.neighbors(grid, starting_position)[..] {
            [] | [_] => return Err(anyhow!("Not enough connections to starting position")),
            [_, next_position] => *next_position,
            _ => return Err(anyhow!("Too many connections to starting position")),
        };
        let mut previous_position = starting_position;
        let mut length = 1;
        while current_position != starting_position {
            let next_position =
                self.find_next_position(grid, previous_position, current_position)?;
            previous_position = current_position;
            current_position = next_position;
            length += 1;
        }
        Ok(length)
    }

    pub fn find_next_position(
        &self,
        grid: &Grid,
        previous_position: Position,
        current_position: Position,
    ) -> Result<Position> {
        debug_println!(
            self.debug,
            "Came from {previous_position:?}, at {current_position:?}, find next position"
        );
        match &self.neighbors(grid, current_position)[..] {
            [] | [_] => Err(anyhow!("Not enough connections")),
            &[pos1, pos2] if pos1 == previous_position => Ok(pos2),
            &[pos1, pos2] if pos2 == previous_position => Ok(pos1),
            [_, _] => Err(anyhow!(
                "No connection to previous position {previous_position:?}"
            )),
            _ => Err(anyhow!("Too many connections")),
        }
    }

    pub fn contained_area(&self, grid: &Grid) -> Result<usize> {
        debug_println!(self.debug, "Find contained for grid:");
        self.debug_print_grid(grid);
        let starting_positions = grid
            .enumerate_row_major()
            .filter(|(_, cell)| matches!(cell, Cell::Start))
            .map(|(index, _)| index)
            .collect::<Vec<_>>();
        let starting_position = match &starting_positions[..] {
            [] => return Err(anyhow!("No starting position found")),
            [position] => *position,
            _ => return Err(anyhow!("Multiple starting positions")),
        };
        let mut current_position = match &self.neighbors(grid, starting_position)[..] {
            [] | [_] => return Err(anyhow!("Not enough connections to starting position")),
            [_, next_position] => *next_position,
            _ => return Err(anyhow!("Too many connections to starting position")),
        };
        let mut previous_position = starting_position;
        let mut path_positions = HashSet::new();
        path_positions.insert(starting_position);
        while current_position != starting_position {
            path_positions.insert(current_position);
            let next_position =
                self.find_next_position(grid, previous_position, current_position)?;
            previous_position = current_position;
            current_position = next_position;
        }
        Ok(self.contained_area_from_path_positions(
            (grid.num_rows(), grid.num_columns()),
            &path_positions,
        ))
    }

    // This doesn't work because it doesn't take into account tiles that are outside the loop but blocked off by the
    // loop, like mentioned with this:

    // In fact, there doesn't even need to be a full tile path to the outside for tiles to count as outside the loop
    // - squeezing between pipes is also allowed! Here, I is still within the loop and O is still outside the loop:

    fn contained_area_from_path_positions(
        &self,
        (num_rows, num_columns): (usize, usize),
        path_positions: &HashSet<Position>,
    ) -> usize {
        let mut marker_grid = Array2D::filled_with(Marker::Empty, num_rows, num_columns);
        for &path_position in path_positions {
            marker_grid[path_position] = Marker::Path;
        }
        debug_println!(self.debug, "Find contained area within path:");
        self.debug_print_marker_grid(&marker_grid);
        debug_println!(self.debug);
        for &path_position in path_positions {
            for neighbor_position in self.raw_neighbors(&marker_grid, path_position) {
                if let Marker::Empty = marker_grid[neighbor_position] {
                    self.fill_marker_grid(&mut marker_grid, neighbor_position);
                }
            }
        }
        marker_grid
            .elements_row_major_iter()
            .filter(|marker| matches!(marker, Marker::Inside))
            .count()
    }

    fn fill_marker_grid(&self, marker_grid: &mut Array2D<Marker>, starting_position: Position) {
        debug_println!(
            self.debug,
            "Filling marker grid starting at {starting_position:?}"
        );
        assert!(matches!(marker_grid[starting_position], Marker::Empty));
        marker_grid[starting_position] = Marker::Inside;
        self.debug_print_marker_grid(marker_grid);
        debug_println!(self.debug);
        let mut positions = VecDeque::new();
        positions.push_back(starting_position);
        let mut seen_edge = false;
        while let Some(position) = positions.pop_front() {
            seen_edge = seen_edge || self.is_edge(marker_grid, position);
            debug_println!(self.debug, "\tLooking at neighbors of {position:?}");
            for neighbor_position in self.raw_neighbors(marker_grid, position) {
                seen_edge = seen_edge || self.is_edge(marker_grid, neighbor_position);
                if let Marker::Empty = marker_grid[neighbor_position] {
                    debug_println!(self.debug, "\tMarking {neighbor_position:?} as inside");
                    marker_grid[neighbor_position] = Marker::Inside;
                    debug_println!(
                        self.debug,
                        "\t\tWill process {neighbor_position:?} neighbors later"
                    );
                    positions.push_back(neighbor_position);
                }
            }
        }
        if !seen_edge {
            debug_println!(
                self.debug,
                "Did NOT see edge when starting at {starting_position:?}"
            );
            return;
        }
        debug_println!(
            self.debug,
            "Saw edge when starting at {starting_position:?}, marking all as outside"
        );
        debug_println!(self.debug, "Before marking as outside:");
        self.debug_print_marker_grid(marker_grid);
        let mut filled_positions = VecDeque::new();
        filled_positions.push_back(starting_position);
        marker_grid[starting_position] = Marker::Outside;
        while let Some(position) = filled_positions.pop_front() {
            for neighbor_position in self.raw_neighbors(marker_grid, position) {
                if let Marker::Inside = marker_grid[neighbor_position] {
                    debug_println!(self.debug, "\tMarking {neighbor_position:?} as outside");
                    marker_grid[neighbor_position] = Marker::Outside;
                    debug_println!(
                        self.debug,
                        "\t\tWill process {neighbor_position:?} neighbors later"
                    );
                    filled_positions.push_back(neighbor_position);
                }
            }
        }
        debug_println!(self.debug, "After marking as outside:");
        self.debug_print_marker_grid(marker_grid);
    }

    fn is_edge<T>(&self, array2d: &Array2D<T>, (row, column): Position) -> bool {
        // row == 0
        //     || row == array2d.num_rows() - 1
        //     || column == 0
        //     || column == array2d.num_columns() - 1
        let is_edge = row == 0
            || row == array2d.num_rows() - 1
            || column == 0
            || column == array2d.num_columns() - 1;
        if is_edge {
            debug_println!(self.debug, "** Found edge at ({row}, {column})");
        }
        is_edge
    }

    pub fn neighbors(&self, grid: &Grid, (row, column): Position) -> Vec<Position> {
        use Cell::*;
        use Direction::*;
        let prev_row = row.checked_sub(1);
        let next_row = if row + 1 >= grid.num_rows() {
            None
        } else {
            Some(row + 1)
        };
        let prev_column = column.checked_sub(1);
        let next_column = if column + 1 >= grid.num_columns() {
            None
        } else {
            Some(column + 1)
        };
        let possible_neighbors = [
            (prev_row, Some(column), North),
            (next_row, Some(column), South),
            (Some(row), prev_column, West),
            (Some(row), next_column, East),
        ];
        let cell = grid[(row, column)];
        possible_neighbors
            .iter()
            .filter_map(|&(row, column, direction)| Some((row?, column?, direction)))
            .filter(|&(_, _, direction)| match cell {
                Pipe(dir1, dir2) => [dir1, dir2].contains(&direction),
                Start => true,
                _ => false,
            })
            .filter(|&(row, column, direction)| match grid[(row, column)] {
                Pipe(dir1, dir2) => [dir1, dir2].contains(&direction.opposite()),
                Start => true,
                _ => false,
            })
            .map(|(row, column, _)| (row, column))
            .collect()
    }

    pub fn raw_neighbors<T>(&self, grid: &Array2D<T>, (row, column): Position) -> Vec<Position> {
        let prev_row = row.checked_sub(1);
        let next_row = if row + 1 >= grid.num_rows() {
            None
        } else {
            Some(row + 1)
        };
        let prev_column = column.checked_sub(1);
        let next_column = if column + 1 >= grid.num_columns() {
            None
        } else {
            Some(column + 1)
        };
        let possible_neighbors = [
            (prev_row, Some(column)),
            (next_row, Some(column)),
            (Some(row), prev_column),
            (Some(row), next_column),
        ];
        possible_neighbors
            .iter()
            .filter_map(|&(row, column)| Some((row?, column?)))
            .collect()
    }

    pub fn debug_print_grid(&self, grid: &Grid) {
        self.debug_print_grid_helper(grid, |cell| cell.to_char())
    }

    pub fn debug_print_marker_grid(&self, marker_grid: &Array2D<Marker>) {
        self.debug_print_grid_helper(marker_grid, |marker| marker.to_char())
    }
    fn debug_print_grid_helper<T, F>(&self, grid: &Array2D<T>, to_char: F)
    where
        F: Fn(&T) -> char,
    {
        let debug: bool = self.debug.into();
        if !debug {
            return;
        }
        for row in grid.rows_iter() {
            for cell in row {
                debug_print!(self.debug, "{}", to_char(cell));
            }
            debug_println!(self.debug);
        }
    }
}

impl Cell {
    pub fn from_char(c: char) -> Option<Self> {
        use Cell::*;
        use Direction::*;
        Some(match c {
            '|' => Pipe(North, South),
            '-' => Pipe(East, West),
            'L' => Pipe(North, East),
            'J' => Pipe(North, West),
            '7' => Pipe(South, West),
            'F' => Pipe(South, East),
            '.' => Ground,
            'S' => Start,
            _ => return None,
        })
    }

    pub fn to_char(self) -> char {
        use Cell::*;
        use Direction::*;
        match self {
            Pipe(North, South) | Pipe(South, North) => '|',
            Pipe(East, West) | Pipe(West, East) => '-',
            Pipe(North, East) | Pipe(East, North) => 'L',
            Pipe(North, West) | Pipe(West, North) => 'J',
            Pipe(South, West) | Pipe(West, South) => '7',
            Pipe(South, East) | Pipe(East, South) => 'F',
            Pipe(_, _) => '@',
            Ground => '.',
            Start => 'S',
        }
    }
}

impl Direction {
    pub fn opposite(self) -> Self {
        use Direction::*;
        match self {
            North => South,
            East => West,
            South => North,
            West => East,
        }
    }
}

impl Marker {
    pub fn to_char(self) -> char {
        match self {
            Marker::Empty => '.',
            Marker::Path => '#',
            Marker::Inside => 'I',
            Marker::Outside => 'O',
        }
    }
}

fn parse_grid(input: &str) -> Result<Grid, String> {
    let (_, grid) = grid
        .terminated(multispace0)
        .all_consuming()
        .parse(input)
        .map_err(|e| e.to_string())?;
    Ok(grid)
}

fn grid(i: &str) -> IResult<Grid> {
    separated_list1(newline, many1(cell))
        .map_res(|rows| Array2D::from_rows(&rows))
        .parse(i)
}

fn cell(i: &str) -> IResult<Cell> {
    map_opt(anychar, Cell::from_char)(i)
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_parse() {
        use Cell::*;
        use Direction::*;
        let input = "-L|F7";
        let (_, actual) = many1(cell)(input).unwrap();
        let expected = vec![
            Pipe(East, West),
            Pipe(North, East),
            Pipe(North, South),
            Pipe(South, East),
            Pipe(South, West),
        ];
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_examples_part1() {
        assert_eq!("4", Day10.part1(Example::Example, Debug::NotDebug));
    }

    #[test]
    fn test_real_part1() {
        assert_eq!("6947", Day10.part1(Example::Real, Debug::NotDebug));
    }

    #[test]
    #[ignore]
    fn test_examples_part2() {
        assert_eq!("0", Day10.part2(Example::Example, Debug::NotDebug));
    }

    #[test]
    #[ignore]
    fn test_real_part2() {
        assert_eq!("0", Day10.part2(Example::Real, Debug::NotDebug));
    }
}
