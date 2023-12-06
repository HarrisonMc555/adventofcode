use crate::days::{Day, Debug, Example, IResult, Part};
use itertools::Itertools;
use nom::bytes::complete::tag;
use nom::character::complete::{alpha1, newline, space1};
use nom::multi::separated_list1;
use nom::sequence::{pair, separated_pair};
use nom::Parser;
use nom_supreme::ParserExt;
use std::fmt::Formatter;

pub struct Day05;

impl Day for Day05 {
    fn number(&self) -> u32 {
        5
    }

    fn part1(&self, example: Example, _debug: Debug) -> String {
        let input = self.read_file(Part::Part1, example);
        let almanac = parse_almanac_data(&input).unwrap();
        almanac.minimum_seed_location().unwrap().to_string()
    }

    fn part2(&self, example: Example, _debug: Debug) -> String {
        let input = self.read_file(Part::Part1, example);
        let almanac_data = parse_almanac_data(&input).unwrap();
        let almanac = Almanac::try_from(&almanac_data).unwrap();
        almanac.find_lowest_location().unwrap().to_string()
    }
}

#[derive(Debug, Hash, Clone, Eq, PartialEq, Ord, PartialOrd)]
struct Almanac {
    seed_ranges: Vec<Range>,
    category_maps: Vec<CategoryMap>,
}

#[derive(Debug, Hash, Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
struct Range {
    start: usize,
    length: usize,
}

#[derive(Debug, Hash, Clone, Eq, PartialEq, Ord, PartialOrd)]
struct AlmanacData {
    seeds: Vec<usize>,
    category_maps: Vec<CategoryMapData>,
}

#[derive(Debug, Hash, Clone, Eq, PartialEq, Ord, PartialOrd)]
struct CategoryMap {
    mappings: Vec<Mapping>,
}

#[derive(Debug, Hash, Clone, Eq, PartialEq, Ord, PartialOrd)]
struct CategoryMapData {
    from: String,
    to: String,
    mappings: Vec<Mapping>,
}

#[derive(Debug, Hash, Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
struct Mapping {
    destination_range_start: usize,
    source_range_start: usize,
    range_length: usize,
}

impl TryFrom<&AlmanacData> for Almanac {
    type Error = String;

    fn try_from(almanac_data: &AlmanacData) -> Result<Self, Self::Error> {
        let seed_ranges = Range::try_from(&almanac_data.seeds)?;
        if !are_category_maps_valid(&almanac_data.category_maps) {
            return Err("Invalid category maps".to_string());
        }
        let category_maps = almanac_data
            .category_maps
            .iter()
            .map(CategoryMap::from)
            .collect::<Vec<_>>();
        Ok(Self {
            seed_ranges,
            category_maps,
        })
    }
}

impl Range {
    fn try_from(seeds: &[usize]) -> Result<Vec<Self>, String> {
        if seeds.len() % 2 != 0 {
            return Err(format!("Odd number of seeds: {}", seeds.len()));
        }
        Ok(seeds
            .iter()
            .tuples()
            .map(|(&start, &length)| Self { start, length })
            .collect())
    }
}

impl From<&CategoryMapData> for CategoryMap {
    fn from(category_map_data: &CategoryMapData) -> Self {
        let mut mappings = category_map_data.mappings.clone();
        mappings.sort_unstable_by_key(|m| m.source_range_start);
        Self { mappings }
    }
}

impl Mapping {
    pub fn source_range_end(self) -> usize {
        self.source_range_start + self.range_length
    }

    pub fn destination_range_end(self) -> usize {
        self.destination_range_start + self.range_length
    }
}

impl Range {
    pub fn end(self) -> usize {
        self.start + self.length
    }
}

impl AlmanacData {
    fn minimum_seed_location(&self) -> Option<usize> {
        self.seeds
            .iter()
            .map(|&seed| map_seed(seed, &self.category_maps))
            .min()
    }
}

fn are_category_maps_valid(category_maps: &[CategoryMapData]) -> bool {
    for (before, after) in category_maps.iter().tuple_windows() {
        if before.to != after.from {
            return false;
        }
    }
    true
}

fn map_seed(seed: usize, category_maps: &[CategoryMapData]) -> usize {
    let mut value = seed;
    for category_map in category_maps {
        value = category_map.map(value);
    }
    value
}

impl Almanac {
    pub fn map_ranges(&self) -> Vec<Range> {
        let mut ranges = self.seed_ranges.clone();
        for category_map in self.category_maps.iter() {
            ranges = category_map.map_ranges(&ranges);
        }
        ranges
    }

    pub fn find_lowest_location(&self) -> Option<usize> {
        self.map_ranges().first().map(|range| range.start)
    }
}

impl CategoryMap {
    pub fn map_ranges(&self, ranges: &[Range]) -> Vec<Range> {
        let mut result = vec![];
        for &range in ranges {
            result.extend(self.map_range(range));
        }
        Range::merge_ranges(result)
    }

    pub fn map_range(&self, range: Range) -> Vec<Range> {
        let mut range_start = range.start;
        let range_end = range_start + range.length;
        let mut result = vec![];
        for mapping in self.mappings.iter() {
            let mapping_start = mapping.source_range_start;
            let mapping_end = mapping_start + mapping.range_length;
            if mapping_end <= range_start {
                // This mapping has not reached this range, try the next one
                continue;
            }
            if range_start < mapping_start {
                // Part of this range is unmapped
                let new_end = usize::min(range_end, mapping_start);
                let new_length = new_end - range_start;
                result.push(Range {
                    start: range_start,
                    length: new_length,
                });
                range_start = new_end;
                if range_start >= range_end {
                    break;
                }
            }
            if range_end <= mapping_start {
                // This mapping (and all future mappings) are fully past this range, we're done
                break;
            }

            // At least part of this mapping overlaps with at least part of this range
            let start_offset = range_start - mapping_start;
            let new_end = usize::min(range_end, mapping_end);
            let new_length = new_end - range_start;
            result.push(Range {
                start: mapping.destination_range_start + start_offset,
                length: new_length,
            });
            range_start = new_end;
            if range_start >= range_end {
                break;
            }
        }
        if range_start < range_end {
            result.push(Range {
                start: range_start,
                length: range_end - range_start,
            });
        }
        result
    }
}

impl Range {
    pub fn merge_ranges<I>(ranges: I) -> Vec<Range>
    where
        I: IntoIterator<Item = Range>,
    {
        let mut ranges = ranges.into_iter().collect::<Vec<Range>>();
        ranges.sort_unstable();
        let mut result = vec![];
        let mut iter = ranges.into_iter();
        let Some(mut current_range) = iter.next() else {
            return result;
        };
        for range in iter {
            let current_start = current_range.start;
            let current_end = current_range.length;
            if current_end < range.start {
                result.push(current_range);
                current_range = range;
                continue;
            } else {
                let range_end = range.start + range.length;
                let new_end = usize::max(current_end, range_end);
                let new_length = new_end - current_start;
                current_range.length = new_length;
            }
        }
        result.push(current_range);
        result
    }
}

impl CategoryMapData {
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

impl std::fmt::Display for Mapping {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}..{} -> {}..{}",
            self.source_range_start,
            self.source_range_end(),
            self.destination_range_start,
            self.destination_range_end()
        )
    }
}

impl std::fmt::Display for Range {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}..{}",
            self.start,
            self.end(),
        )
    }
}

struct DisplayVec<'a, T>(&'a Vec<T>);

impl <'a, T: std::fmt::Display> std::fmt::Display for DisplayVec<'a, T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "[")?;
        let mut iter = self.0.iter();
        let Some(first) = iter.next() else {
            return write!(f, "]");
        };
        write!(f, "{first}")?;
        for element in iter {
            write!(f, ", {element}")?;
        }
        write!(f, "]")
    }
}

fn parse_almanac_data(input: &str) -> Result<AlmanacData, String> {
    almanac(input)
        .map(|(_, almanac)| almanac)
        .map_err(|e| e.to_string())
}

fn almanac(i: &str) -> IResult<AlmanacData> {
    separated_pair(seeds, blank_line, category_maps)
        .map(|(seeds, category_maps)| AlmanacData {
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

fn category_maps(i: &str) -> IResult<Vec<CategoryMapData>> {
    separated_list1(blank_line, category_map)(i)
}

fn category_map(i: &str) -> IResult<CategoryMapData> {
    separated_pair(category_map_header, newline, mappings)
        .map(|((from, to), mappings)| CategoryMapData { from, to, mappings })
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
        let almanac = parse_almanac_data(&input).unwrap();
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
    fn test_examples_part2() {
        assert_eq!("46", Day05.part2(Example::Example, Debug::NotDebug));
    }

    #[test]
    fn test_real_part2() {
        assert_eq!("46294175", Day05.part2(Example::Real, Debug::NotDebug));
    }
}
