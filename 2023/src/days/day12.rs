use crate::days::{Day, Debug, Example, IResult, Part};
use anyhow::anyhow;
use nom::bytes::complete::tag;
use nom::character::complete::{anychar, multispace0, newline, space1};
use nom::multi::{many1, separated_list1};
use nom::sequence::separated_pair;
use nom::Parser;
use nom_supreme::ParserExt;
use std::fmt::Formatter;

pub struct Day12;

impl Day for Day12 {
    fn number(&self) -> u32 {
        12
    }

    fn part1(&self, example: Example, _debug: Debug) -> String {
        let input = self.read_file(Part::Part1, example);
        let records = parse_records(&input).unwrap();
        records
            .into_iter()
            .map(|record| record.num_possible_arrangements())
            .sum::<usize>()
            .to_string()
    }

    fn part2(&self, _example: Example, _debug: Debug) -> String {
        todo!()
    }
}

#[derive(Debug, Hash, Clone, Eq, PartialEq, Ord, PartialOrd)]
struct Record {
    conditions: Vec<PossibleCondition>,
    damaged_spring_lengths: Vec<usize>,
}

#[derive(Hash, Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
enum PossibleCondition {
    Operational,
    Damaged,
    Unknown,
}

#[derive(Debug, Hash, Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
enum Condition {
    Operational,
    Damaged,
}

impl Record {
    fn num_possible_arrangements(&self) -> usize {
        let num_unknown = self.num_unknown();
        let max_num_possible_arrangements = 1 << num_unknown;
        (0..max_num_possible_arrangements)
            .filter(|&i| self.is_valid_arrangement(i))
            .count()
    }

    fn is_valid_arrangement(&self, unknowns: usize) -> bool {
        let mut unknown_iter = BitIterator::new(unknowns);
        let mut expected_group_lengths = self.damaged_spring_lengths.iter();
        let mut group_length = None;
        let mut process_complete_group = |length| matches!(expected_group_lengths.next(), Some(&expected_length) if expected_length == length);
        let mut process_condition = |condition| match condition {
            Condition::Operational => match group_length.take() {
                Some(length) => process_complete_group(length),
                None => true,
            },

            Condition::Damaged => {
                *group_length.get_or_insert(0) += 1;
                true
            }
        };
        for condition in self.conditions.iter() {
            if !match condition {
                PossibleCondition::Operational => process_condition(Condition::Operational),
                PossibleCondition::Damaged => process_condition(Condition::Damaged),
                PossibleCondition::Unknown => {
                    let is_damaged = unknown_iter.next().expect("Value from BitIterator");
                    let condition = if is_damaged {
                        Condition::Damaged
                    } else {
                        Condition::Operational
                    };
                    process_condition(condition)
                }
            } {
                return false;
            }
        }
        if let Some(length) = group_length {
            if !process_complete_group(length) {
                return false;
            }
        }
        if expected_group_lengths.next().is_some() {
            return false;
        }
        true
    }

    fn num_unknown(&self) -> usize {
        self.conditions
            .iter()
            .filter(|&&c| c == PossibleCondition::Unknown)
            .count()
    }
}

struct BitIterator {
    value: usize,
    index: usize,
}

impl Iterator for BitIterator {
    type Item = bool;

    fn next(&mut self) -> Option<Self::Item> {
        let bit_set = self.value & (1 << self.index) != 0;
        self.index += 1;
        Some(bit_set)
    }
}

impl BitIterator {
    pub fn new(value: usize) -> Self {
        Self { value, index: 0 }
    }
}

impl PossibleCondition {
    pub fn from_char(c: char) -> Result<Self, char> {
        Ok(match c {
            '.' => Self::Operational,
            '#' => Self::Damaged,
            '?' => Self::Unknown,
            _ => return Err(c),
        })
    }
}

impl std::fmt::Debug for PossibleCondition {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let c = match self {
            PossibleCondition::Operational => '.',
            PossibleCondition::Damaged => '#',
            PossibleCondition::Unknown => '?',
        };
        write!(f, "{c}")
    }
}

fn parse_records(input: &str) -> Result<Vec<Record>, String> {
    records
        .terminated(multispace0)
        .all_consuming()
        .parse(input)
        .map(|(_, records)| records)
        .map_err(|e| e.to_string())
}

fn records(i: &str) -> IResult<Vec<Record>> {
    separated_list1(newline, record)(i)
}

fn record(i: &str) -> IResult<Record> {
    separated_pair(conditions, space1, damaged_spring_lengths)
        .map(|(conditions, damaged_spring_lengths)| Record {
            conditions,
            damaged_spring_lengths,
        })
        .parse(i)
}

fn conditions(i: &str) -> IResult<Vec<PossibleCondition>> {
    many1(condition)(i)
}

fn condition(i: &str) -> IResult<PossibleCondition> {
    anychar
        .map_res(|c| {
            PossibleCondition::from_char(c).map_err(|c| anyhow!("Invalid condition character {c}"))
        })
        .parse(i)
}

fn damaged_spring_lengths(i: &str) -> IResult<Vec<usize>> {
    separated_list1(tag(","), nom::character::complete::u64.map(|x| x as usize))(i)
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_parse() {
        let input = Day12.read_file(Part::Part1, Example::Example);
        let records = parse_records(&input).unwrap();
        let o = PossibleCondition::Operational;
        let d = PossibleCondition::Damaged;
        let u = PossibleCondition::Unknown;
        let record0 = Record {
            conditions: vec![u, u, u, o, d, d, d],
            damaged_spring_lengths: vec![1, 1, 3],
        };
        assert_eq!(record0, records[0]);
    }

    #[test]
    fn test_examples_part1() {
        let parse = |i| record(i).unwrap().1;
        let record = parse("???.### 1,1,3");
        assert_eq!(1, record.num_possible_arrangements());
        let record = parse(".??..??...?##. 1,1,3");
        assert_eq!(4, record.num_possible_arrangements());
        let record = parse("?#?#?#?#?#?#?#? 1,3,1,6");
        assert_eq!(1, record.num_possible_arrangements());
        let record = parse("????.#...#... 4,1,1");
        assert_eq!(1, record.num_possible_arrangements());
        let record = parse("????.######..#####. 1,6,5");
        assert_eq!(4, record.num_possible_arrangements());
        let record = parse("?###???????? 3,2,1");
        assert_eq!(10, record.num_possible_arrangements());

        assert_eq!("21", Day12.part1(Example::Example, Debug::NotDebug));
    }

    #[test]
    #[ignore]
    fn test_real_part1() {
        assert_eq!("0", Day12.part1(Example::Real, Debug::NotDebug));
    }

    #[test]
    #[ignore]
    fn test_examples_part2() {
        assert_eq!("0", Day12.part2(Example::Example, Debug::NotDebug));
    }

    #[test]
    #[ignore]
    fn test_real_part2() {
        assert_eq!("0", Day12.part2(Example::Real, Debug::NotDebug));
    }
}
