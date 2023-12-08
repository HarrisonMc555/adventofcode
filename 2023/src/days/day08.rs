use crate::days::{Day, Debug, Example, IResult, Part};
use nom::bytes::complete::{tag, take};
use nom::character::complete::{anychar, multispace0, newline};
use nom::combinator::map_opt;
use nom::multi::{many1, separated_list1};
use nom::sequence::{delimited, pair, separated_pair};
use nom::Parser;
use nom_supreme::ParserExt;
use std::collections::HashMap;
use std::fmt::Formatter;

pub struct Day08;

impl Day for Day08 {
    fn number(&self) -> u32 {
        8
    }

    fn part1(&self, example: Example, _debug: Debug) -> String {
        let input = self.read_file(Part::Part1, example);
        let map_document = parse_map_document(&input).unwrap();
        path_len(&map_document).unwrap().to_string()
    }

    fn part2(&self, _example: Example, _debug: Debug) -> String {
        todo!()
    }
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

fn path_len(map_document: &MapDocument) -> Option<usize> {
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
        let actual = path_len(&map_document).unwrap();
        assert_eq!(6, actual);
    }

    #[test]
    fn test_real_part1() {
        assert_eq!("17263", Day08.part1(Example::Real, Debug::NotDebug));
    }

    #[test]
    #[ignore]
    fn test_examples_part2() {
        assert_eq!("0", Day08.part2(Example::Example, Debug::NotDebug));
    }

    #[test]
    #[ignore]
    fn test_real_part2() {
        assert_eq!("0", Day08.part2(Example::Real, Debug::NotDebug));
    }
}
