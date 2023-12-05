use crate::days::{Day, Debug, Example, IResult, Part};
use itertools::Itertools;
use nom::bytes::complete::tag;
use nom::character::complete::{alpha1, newline, space1};
use nom::multi::separated_list1;
use nom::sequence::{pair, separated_pair};
use nom::Parser;
use nom_supreme::ParserExt;

pub struct Day05;

impl Day for Day05 {
    fn number(&self) -> u32 {
        5
    }

    fn part1(&self, example: Example, _debug: Debug) -> String {
        let input = self.read_file(Part::Part1, example);
        let almanac = parse_almanac(&input).unwrap();
        almanac.minimum_seed_location().unwrap().to_string()
    }

    fn part2(&self, _example: Example, _debug: Debug) -> String {
        todo!()
    }
}

#[derive(Debug, Hash, Eq, PartialEq, Ord, PartialOrd)]
struct Almanac {
    seeds: Vec<usize>,
    category_maps: Vec<CategoryMap>,
}

#[derive(Debug, Hash, Eq, PartialEq, Ord, PartialOrd)]
struct CategoryMap {
    from: String,
    to: String,
    mappings: Vec<Mapping>,
}

#[derive(Debug, Hash, Eq, PartialEq, Ord, PartialOrd)]
struct Mapping {
    destination_range_start: usize,
    source_range_start: usize,
    range_length: usize,
}

impl Almanac {
    fn minimum_seed_location(&self) -> Option<usize> {
        self.seeds
            .iter()
            .map(|&seed| map_seed(seed, &self.category_maps))
            .min()
    }
}

fn are_category_maps_valid(category_maps: &[CategoryMap]) -> bool {
    for (before, after) in category_maps.iter().tuple_windows() {
        if before.to != after.from {
            return false;
        }
    }
    true
}

fn map_seed(seed: usize, category_maps: &[CategoryMap]) -> usize {
    let mut value = seed;
    for category_map in category_maps {
        value = category_map.map(value);
    }
    value
}

impl CategoryMap {
    pub fn map(&self, value: usize) -> usize {
        for mapping in self.mappings.iter() {
            let source_min = mapping.source_range_start;
            if value < source_min {
                continue;
            }
            let offset = value - source_min;
            if offset >= mapping.range_length {
                continue;
            }
            return mapping.destination_range_start + offset;
        }
        value
    }
}

fn parse_almanac(input: &str) -> Result<Almanac, String> {
    almanac(input)
        .map(|(_, almanac)| almanac)
        .map_err(|e| e.to_string())
}

fn almanac(i: &str) -> IResult<Almanac> {
    separated_pair(seeds, blank_line, category_maps)
        .map(|(seeds, category_maps)| Almanac {
            seeds,
            category_maps,
        })
        .parse(i)
}

fn seeds(i: &str) -> IResult<Vec<usize>> {
    tag("seeds: ")
        .precedes(separated_list1(space1, parse_usize))
        .parse(i)
}

fn category_maps(i: &str) -> IResult<Vec<CategoryMap>> {
    separated_list1(blank_line, category_map)(i)
}

fn category_map(i: &str) -> IResult<CategoryMap> {
    separated_pair(category_map_header, newline, mappings)
        .map(|((from, to), mappings)| CategoryMap { from, to, mappings })
        .parse(i)
}

fn category_map_header(i: &str) -> IResult<(String, String)> {
    separated_pair(alpha1::<&str, _>, tag("-to-"), alpha1)
        .terminated(tag(" map:"))
        .map(|(from, to)| (from.to_string(), to.to_string()))
        .parse(i)
}

fn mappings(i: &str) -> IResult<Vec<Mapping>> {
    separated_list1(newline, mapping)(i)
}

fn mapping(i: &str) -> IResult<Mapping> {
    separated_list1(space1, parse_usize)
        .map_res(|nums| match nums[..] {
            [destination_range_start, source_range_start, range_length] => Ok(Mapping {
                destination_range_start,
                source_range_start,
                range_length,
            }),
            _ => Err(format!("Invalid mapping: {nums:?}")),
        })
        .parse(i)
}

fn parse_usize(i: &str) -> IResult<usize> {
    nom::character::complete::u32.map(|x| x as usize).parse(i)
}

fn blank_line(i: &str) -> IResult<()> {
    pair(newline, newline).map(|_| ()).parse(i)
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_parse() {
        let input = Day05.read_file(Part::Part1, Example::Example);
        let almanac = parse_almanac(&input).unwrap();
        assert_eq!(vec![79, 14, 55, 13], almanac.seeds);
        let category_maps = almanac.category_maps;
        assert_eq!(7, category_maps.len());
        let category_map = &category_maps[0];
        assert_eq!("seed", category_map.from);
        assert_eq!("soil", category_map.to);
        let mappings = &category_map.mappings;
        assert_eq!(2, mappings.len());
        let mapping = &mappings[0];
        let expected = Mapping {
            destination_range_start: 50,
            source_range_start: 98,
            range_length: 2,
        };
        assert_eq!(&expected, mapping);
    }

    #[test]
    fn test_examples_part1() {
        assert_eq!("35", Day05.part1(Example::Example, Debug::NotDebug));
    }

    #[test]
    fn test_real_part1() {
        assert_eq!("484023871", Day05.part1(Example::Real, Debug::NotDebug));
    }

    #[test]
    #[ignore]
    fn test_examples_part2() {
        assert_eq!("0", Day05.part2(Example::Example, Debug::NotDebug));
    }

    #[test]
    #[ignore]
    fn test_real_part2() {
        assert_eq!("0", Day05.part2(Example::Real, Debug::NotDebug));
    }
}
