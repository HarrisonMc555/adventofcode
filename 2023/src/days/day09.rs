use crate::days::{Day, Debug, Example, IResult, Part};
use crate::debug_println;
use itertools::Itertools;
use nom::character::complete::{multispace0, newline, space1};
use nom::multi::separated_list1;
use nom::Parser;
use nom_supreme::ParserExt;

pub struct Day09;

impl Day for Day09 {
    fn number(&self) -> u32 {
        9
    }

    fn part1(&self, example: Example, debug: Debug) -> String {
        let input = self.read_file(Part::Part1, example);
        let oasis = parse_oasis(&input).unwrap();
        let runner = Runner { debug };
        oasis
            .histories
            .iter()
            .map(|history| runner.extrapolate_next_value(history))
            .sum::<Value>()
            .to_string()
    }

    fn part2(&self, example: Example, debug: Debug) -> String {
        let input = self.read_file(Part::Part1, example);
        let oasis = parse_oasis(&input).unwrap();
        let runner = Runner { debug };
        oasis
            .histories
            .iter()
            .map(|history| runner.extrapolate_previous_value(history))
            .sum::<Value>()
            .to_string()
    }
}

struct Runner {
    debug: Debug,
}

#[derive(Debug, Hash, Clone, Eq, PartialEq, Ord, PartialOrd)]
struct Oasis {
    histories: Vec<History>,
}

#[derive(Debug, Hash, Clone, Eq, PartialEq, Ord, PartialOrd)]
struct History(Vec<Value>);

type Value = i64;

impl Runner {
    pub fn extrapolate_next_value(&self, history: &History) -> Value {
        let mut last_values = vec![];
        let mut cur_row = history.0.clone();
        debug_println!(self.debug, "Starting row: {cur_row:?}");
        while !cur_row.iter().all(|&value| value == 0) {
            last_values.push(*cur_row.last().unwrap());
            cur_row = cur_row
                .iter()
                .tuple_windows()
                .map(|(value1, value2)| value2 - value1)
                .collect();
            debug_println!(self.debug, "Current row: {cur_row:?}");
        }

        debug_println!(self.debug, "Finished, last values: {last_values:?}");
        let value = last_values.into_iter().sum();
        debug_println!(self.debug, "Sum: {value}");
        debug_println!(self.debug);
        value
    }

    pub fn extrapolate_previous_value(&self, history: &History) -> Value {
        let mut first_values = vec![];
        let mut cur_row = history.0.clone();
        debug_println!(self.debug, "Starting row: {cur_row:?}");
        while !cur_row.iter().all(|&value| value == 0) {
            first_values.push(cur_row[0]);
            cur_row = cur_row
                .iter()
                .tuple_windows()
                .map(|(value1, value2)| value2 - value1)
                .collect();
            debug_println!(self.debug, "Current row: {cur_row:?}");
        }

        debug_println!(self.debug, "Finished, first values: {first_values:?}");
        let value = first_values
            .into_iter()
            .zip([1, -1].iter().cycle())
            .map(|(value, coefficient)| value * coefficient)
            .sum::<Value>();
        debug_println!(self.debug, "Alternating sum: {value}");
        debug_println!(self.debug);
        value
    }
}

fn parse_oasis(input: &str) -> Result<Oasis, String> {
    oasis
        .terminated(multispace0)
        .all_consuming()
        .parse(input)
        .map(|(_, oasis)| oasis)
        .map_err(|e| e.to_string())
}

fn oasis(i: &str) -> IResult<Oasis> {
    separated_list1(newline, history)
        .map(|histories| Oasis { histories })
        .parse(i)
}

fn history(i: &str) -> IResult<History> {
    separated_list1(space1, value).map(History).parse(i)
}

fn value(i: &str) -> IResult<Value> {
    nom::character::complete::i64.parse(i)
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_parse() {
        let line = "0 3 6 9 12 15";
        let (_, actual) = history(line).unwrap();
        let expected = History(vec![0, 3, 6, 9, 12, 15]);
        assert_eq!(expected, actual);

        let input = Day09.read_file(Part::Part1, Example::Example);
        let actual = parse_oasis(&input);
        assert!(actual.is_ok());
        let actual = actual.unwrap();
        assert_eq!(expected, actual.histories[0]);
    }

    #[test]
    fn test_examples_part1() {
        assert_eq!("114", Day09.part1(Example::Example, Debug::Debug));
    }

    #[test]
    fn test_real_part1() {
        assert_eq!("1743490457", Day09.part1(Example::Real, Debug::NotDebug));
    }

    #[test]
    fn test_examples_part2() {
        assert_eq!("2", Day09.part2(Example::Example, Debug::NotDebug));
    }

    #[test]
    fn test_real_part2() {
        assert_eq!("1053", Day09.part2(Example::Real, Debug::NotDebug));
    }
}
