use crate::days::{Day, Debug, Example, IResult, Part};
use crate::debug_println;
use nom::bytes::complete::tag;
use nom::character::complete::{digit1, multispace0, newline, space0, space1};
use nom::multi::{separated_list0, separated_list1};
use nom::sequence::separated_pair;
use nom::Parser;
use nom_supreme::ParserExt;
use std::cmp::Ordering;

pub struct Day06;

impl Day for Day06 {
    fn number(&self) -> u32 {
        6
    }

    fn part1(&self, example: Example, debug: Debug) -> String {
        let input = self.read_file(Part::Part1, example);
        let race_infos = parse_race_infos(&input).unwrap();
        let runner = Runner { debug };
        race_infos
            .into_iter()
            .map(|race_info| runner.num_ways_beat_race(race_info))
            .product::<usize>()
            .to_string()
    }

    fn part2(&self, example: Example, debug: Debug) -> String {
        let input = self.read_file(Part::Part1, example);
        let race_info = parse_race_info_part2(&input).unwrap();
        let runner = Runner { debug };
        runner.num_ways_beat_race(race_info).to_string()
    }
}

#[derive(Debug, Hash, Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
struct RaceInfo {
    time: Time,
    distance: Distance,
}

#[derive(Debug, Hash, Copy, Clone, Eq, PartialEq)]
struct Time(usize);

#[derive(Debug, Hash, Copy, Clone, Eq, PartialEq)]
struct Distance(usize);

struct Runner {
    debug: Debug,
}

impl Runner {
    fn num_ways_beat_race(&self, race_info: RaceInfo) -> usize {
        let (min_button_time, max_button_time) = self.get_button_time_min_max(race_info);
        debug_println!(self.debug, "Race {race_info:?} can win with anything between {min_button_time:?} and {max_button_time:?}");
        let optimal_time = Time(race_info.time.0 / 2);
        let max_distance = self.get_distance(race_info.time, optimal_time);
        let num_ways = max_button_time.0 - min_button_time.0 + 1;
        let mut num_to_remove = 0;
        debug_println!(self.debug, "\tMax distance is {max_distance:?}");
        if self.get_distance(race_info.time, min_button_time) <= race_info.distance {
            num_to_remove += 1;
        }
        if self.get_distance(race_info.time, max_button_time) <= race_info.distance {
            num_to_remove += 1;
        }
        debug_println!(
            self.debug,
            "\tThere were originally {num_ways} ways to beat, need to remove {num_to_remove}"
        );
        num_ways - num_to_remove
    }

    fn get_distance(&self, race_time: Time, button_time: Time) -> Distance {
        let x = button_time.0;
        let t = race_time.0;
        Distance(x * t - x * x)
    }

    fn get_button_time_min_max(&self, race_info: RaceInfo) -> (Time, Time) {
        let t = race_info.time.0 as f64;
        let d = race_info.distance.0 as f64;
        let radicand = t * t - 4.0 * d;
        let sqrt = radicand.sqrt();
        let min = (t - sqrt) / 2.0;
        let max = (t + sqrt) / 2.0;
        let min = Time(min.floor() as usize);
        let max = Time(max.ceil() as usize);
        (min, max)
    }
}

impl Ord for Time {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.cmp(&other.0)
    }
}

impl PartialOrd for Time {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Distance {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.cmp(&other.0)
    }
}

impl PartialOrd for Distance {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn parse_race_infos(input: &str) -> Result<Vec<RaceInfo>, String> {
    let (remaining, (times, distances)) =
        parse_times_and_distances(input).map_err(|e| e.to_string())?;
    if !remaining.is_empty() {
        return Err(format!("Unprocessed input: {remaining}"));
    }
    if times.len() != distances.len() {
        return Err(format!(
            "Expected same number of times ({}) and distances ({})",
            times.len(),
            distances.len()
        ));
    }
    let race_info = times
        .into_iter()
        .zip(distances)
        .map(|(time, distance)| RaceInfo { time, distance })
        .collect();
    Ok(race_info)
}

fn parse_times_and_distances(i: &str) -> IResult<(Vec<Time>, Vec<Distance>)> {
    separated_pair(times, newline, distances)
        .terminated(multispace0)
        .parse(i)
}

fn times(i: &str) -> IResult<Vec<Time>> {
    tag("Time:")
        .precedes(space0)
        .precedes(separated_list0(space1, time))
        .parse(i)
}

fn time(i: &str) -> IResult<Time> {
    nom::character::complete::u32
        .map(|t| Time(t as usize))
        .parse(i)
}

fn distances(i: &str) -> IResult<Vec<Distance>> {
    tag("Distance:")
        .precedes(space0)
        .precedes(separated_list0(space1, distance))
        .parse(i)
}

fn distance(i: &str) -> IResult<Distance> {
    nom::character::complete::u32
        .map(|t| Distance(t as usize))
        .parse(i)
}

fn parse_race_info_part2(input: &str) -> Result<RaceInfo, String> {
    let (remaining, race_info) = race_info(input).map_err(|e| e.to_string())?;
    if !remaining.is_empty() {
        return Err(format!("Unprocessed input: {remaining}"));
    }
    Ok(race_info)
}

fn race_info(i: &str) -> IResult<RaceInfo> {
    separated_pair(time_part2, newline, distance_part2)
        .terminated(multispace0)
        .map(|(time, distance)| RaceInfo { time, distance })
        .parse(i)
}

fn time_part2(i: &str) -> IResult<Time> {
    tag("Time:")
        .precedes(space0)
        .precedes(space_separated_usize)
        .map(Time)
        .parse(i)
}

fn distance_part2(i: &str) -> IResult<Distance> {
    tag("Distance:")
        .precedes(space0)
        .precedes(space_separated_usize)
        .map(Distance)
        .parse(i)
}

fn space_separated_usize(i: &str) -> IResult<usize> {
    separated_list1(space1, digit1)
        .map_res(|digits| digits.join("").parse::<usize>())
        .parse(i)
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_examples_part1() {
        assert_eq!("288", Day06.part1(Example::Example, Debug::NotDebug));
    }

    #[test]
    fn test_real_part1() {
        assert_eq!("1195150", Day06.part1(Example::Real, Debug::NotDebug));
    }

    #[test]
    fn test_examples_part2() {
        assert_eq!("71503", Day06.part2(Example::Example, Debug::NotDebug));
    }

    #[test]
    fn test_real_part2() {
        assert_eq!("42550411", Day06.part2(Example::Real, Debug::NotDebug));
    }
}
