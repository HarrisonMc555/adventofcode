use crate::days::{Day, Debug, Example, IResult, Part};
use crate::debug_println;
use nom::bytes::complete::{tag, take};
use nom::character::complete::{anychar, multispace0, newline};
use nom::combinator::map_opt;
use nom::multi::{many1, separated_list1};
use nom::sequence::{delimited, pair, separated_pair};
use nom::Parser;
use nom_supreme::ParserExt;
use num_integer::Integer;
use std::collections::HashMap;
use std::fmt::Formatter;

pub struct Day08;

impl Day for Day08 {
    fn number(&self) -> u32 {
        8
    }

    fn part1(&self, example: Example, debug: Debug) -> String {
        let input = self.read_file(Part::Part1, example);
        let map_document = parse_map_document(&input).unwrap();
        let runner = Runner { debug };
        runner.path_len(&map_document).unwrap().to_string()
    }

    fn part2(&self, example: Example, debug: Debug) -> String {
        let input = self.read_file(Part::Part2, example);
        let map_document = parse_map_document(&input).unwrap();
        let runner = Runner { debug };
        runner.path_len_part2(&map_document).unwrap().to_string()
    }
}

struct Runner {
    debug: Debug,
}

#[derive(Debug, Hash, Clone, Eq, PartialEq, Ord, PartialOrd)]
struct MapDocument {
    directions: Vec<Direction>,
    nodes: Vec<Node>,
}

#[derive(Debug, Hash, Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
enum Direction {
    Left,
    Right,
}

#[derive(Debug, Hash, Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
struct Node {
    id: NodeId,
    left: NodeId,
    right: NodeId,
}

const NODE_ID_LEN: usize = 3;
#[derive(Hash, Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
struct NodeId([char; NODE_ID_LEN]);
const NODE_ID_START: NodeId = NodeId(['A', 'A', 'A']);
const NODE_ID_END: NodeId = NodeId(['Z', 'Z', 'Z']);
const NODE_ID_START_SUFFIX: char = 'A';
const NODE_ID_END_SUFFIX: char = 'Z';

impl Runner {
    fn path_len(&self, map_document: &MapDocument) -> Option<usize> {
        let node_map = map_document
            .nodes
            .iter()
            .map(|node| (node.id, (node.left, node.right)))
            .collect::<HashMap<_, _>>();
        let mut cur_node_id = NODE_ID_START;
        for (index, direction) in map_document.directions.iter().cycle().enumerate() {
            if cur_node_id == NODE_ID_END {
                return Some(index);
            }
            let (left, right) = node_map.get(&cur_node_id)?;
            cur_node_id = *match direction {
                Direction::Left => left,
                Direction::Right => right,
            };
        }
        None
    }

    fn path_len_part2(&self, map_document: &MapDocument) -> Option<usize> {
        let node_map = map_document
            .nodes
            .iter()
            .map(|node| (node.id, (node.left, node.right)))
            .collect::<HashMap<_, _>>();
        debug_println!(self.debug, "Node Map:\n{node_map:?}");
        let starting_node_ids = map_document
            .nodes
            .iter()
            .map(|node| node.id)
            .filter(|id| id.suffix() == NODE_ID_START_SUFFIX)
            .collect::<Vec<_>>();
        debug_println!(self.debug, "Starting Node IDs:\n{starting_node_ids:?}");
        let cycle_infos = starting_node_ids
            .into_iter()
            .map(|id| CycleInfo::new(&map_document.directions, &node_map, id))
            .collect::<Option<Vec<_>>>()?;
        debug_println!(self.debug, "Cycle Infos:\n{cycle_infos:#?}");

        let (info, rest_infos) = cycle_infos.split_first().unwrap();
        let mut info = info.clone();
        debug_println!(self.debug, "Initial info:\n{info:#?}");
        for other_info in rest_infos {
            debug_println!(self.debug, "Merge:\n{other_info:#?}");
            let cycle_start = usize::max(info.cycle_start, other_info.cycle_start);
            let cycle_len = usize::lcm(&info.cycle_len, &other_info.cycle_len);
            let max_value = cycle_start + cycle_len;
            let values = info
                .iter()
                .take_while(|&value| value < max_value)
                .filter(|&value| other_info.contains(value))
                .collect::<Vec<_>>();
            let prefix_index = values.partition_point(|&value| value < cycle_start);
            let (prefix, cycle) = values.split_at(prefix_index);
            let cycle = cycle.iter().map(|value| value - cycle_start).collect();
            info = CycleInfo {
                prefix: prefix.to_vec(),
                cycle_start,
                cycle_len,
                cycle,
            };
            debug_println!(self.debug, "Info:\n{info:#?}");
        }
        info.into_iter().next()
    }
}

#[derive(Debug, Hash, Clone, Eq, PartialEq, Ord, PartialOrd)]
struct CycleInfo {
    prefix: Vec<usize>,
    cycle_start: usize,
    cycle_len: usize,
    cycle: Vec<usize>,
}

impl CycleInfo {
    pub fn new(
        directions: &[Direction],
        node_map: &HashMap<NodeId, (NodeId, NodeId)>,
        node_id_start: NodeId,
    ) -> Option<Self> {
        let mut cur_node_id = node_id_start;
        let mut seen = HashMap::<(usize, NodeId), usize>::new();
        let mut valid_ends = vec![];
        for (total_index, (direction_index, direction)) in
            directions.iter().enumerate().cycle().enumerate()
        {
            let state = (direction_index, cur_node_id);
            if let Some(prev_total_index) = seen.get(&state) {
                let valid_ends_index = valid_ends.partition_point(|i| i < prev_total_index);
                let (prefix, cycle) = valid_ends.split_at(valid_ends_index);
                let cycle = cycle.iter().map(|i| i - prev_total_index);
                return Some(Self {
                    prefix: prefix.to_vec(),
                    cycle_start: *prev_total_index,
                    cycle_len: total_index - prev_total_index,
                    cycle: cycle.collect(),
                });
            }
            seen.insert(state, total_index);
            let valid_end = cur_node_id.suffix() == NODE_ID_END_SUFFIX;
            if valid_end {
                valid_ends.push(total_index);
            }

            let (left, right) = node_map.get(&cur_node_id)?;
            cur_node_id = *match direction {
                Direction::Left => left,
                Direction::Right => right,
            };
        }
        None
    }

    pub fn contains(&self, value: usize) -> bool {
        if value < self.cycle_start {
            return self.prefix.binary_search(&value).is_ok();
        }
        let index = (value - self.cycle_start) % self.cycle_len;
        self.cycle.binary_search(&index).is_ok()
    }

    pub fn iter(&self) -> impl Iterator<Item = usize> + '_ {
        let cycle_iterator = (0..).flat_map(move |cycle_index| {
            self.cycle.iter().map(move |inner_index| {
                self.cycle_start + cycle_index * self.cycle_len + inner_index
            })
        });
        self.prefix.iter().copied().chain(cycle_iterator)
    }

    pub fn into_iter(self) -> impl Iterator<Item = usize> {
        let cycle = self.cycle;
        let cycle_iterator = (0..).flat_map(move |cycle_index| {
            cycle.clone().into_iter().map(move |inner_index| {
                self.cycle_start + cycle_index * self.cycle_len + inner_index
            })
        });
        self.prefix.into_iter().chain(cycle_iterator)
    }
}

impl Direction {
    pub fn to_char(self) -> char {
        match self {
            Self::Left => 'L',
            Self::Right => 'R',
        }
    }

    pub fn from_char(c: char) -> Option<Self> {
        Some(match c {
            'L' => Self::Left,
            'R' => Self::Right,
            _ => return None,
        })
    }
}

impl NodeId {
    pub fn from_str(string: &str) -> Option<Self> {
        string
            .chars()
            .collect::<Vec<_>>()
            .try_into()
            .ok()
            .map(NodeId)
    }

    pub fn suffix(&self) -> char {
        self.0[2]
    }
}

fn parse_map_document(input: &str) -> Result<MapDocument, String> {
    map_document
        .terminated(multispace0)
        .all_consuming()
        .parse(input)
        .map(|(_, map)| map)
        .map_err(|e| e.to_string())
}

fn map_document(i: &str) -> IResult<MapDocument> {
    separated_pair(directions, pair(newline, newline), nodes)
        .map(|(directions, nodes)| MapDocument { directions, nodes })
        .parse(i)
}

fn directions(i: &str) -> IResult<Vec<Direction>> {
    many1(direction)(i)
}

fn direction(i: &str) -> IResult<Direction> {
    map_opt(anychar, Direction::from_char)(i)
}

fn nodes(i: &str) -> IResult<Vec<Node>> {
    separated_list1(newline, node)(i)
}

fn node(i: &str) -> IResult<Node> {
    separated_pair(node_id, tag(" = "), left_right)
        .map(|(id, (left, right))| Node { id, left, right })
        .parse(i)
}

fn node_id(i: &str) -> IResult<NodeId> {
    map_opt(take(NODE_ID_LEN), NodeId::from_str)(i)
}

fn left_right(i: &str) -> IResult<(NodeId, NodeId)> {
    let inner = separated_pair(node_id, tag(", "), node_id);
    delimited(tag("("), inner, tag(")"))(i)
}

impl std::fmt::Display for NodeId {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let [a, b, c] = self.0;
        write!(f, "{}{}{}", a, b, c)
    }
}

impl std::fmt::Debug for NodeId {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_examples_part1() {
        assert_eq!("2", Day08.part1(Example::Example, Debug::NotDebug));

        let input = "LLR\n\
                    \n\
                    AAA = (BBB, BBB)\n\
                    BBB = (AAA, ZZZ)\n\
                    ZZZ = (ZZZ, ZZZ)";
        let map_document = parse_map_document(input).unwrap();
        let runner = Runner {
            debug: Debug::NotDebug,
        };
        let actual = runner.path_len(&map_document).unwrap();
        assert_eq!(6, actual);
    }

    #[test]
    fn test_real_part1() {
        assert_eq!("17263", Day08.part1(Example::Real, Debug::NotDebug));
    }

    #[test]
    fn test_examples_part2() {
        assert_eq!("6", Day08.part2(Example::Example, Debug::NotDebug));
    }

    #[test]
    fn test_real_part2() {
        assert_eq!(
            "14631604759649",
            Day08.part2(Example::Real, Debug::NotDebug)
        );
    }
}
