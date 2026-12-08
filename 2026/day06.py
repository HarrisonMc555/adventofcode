#!/usr/bin/env python

'''
Advent of Code 2026 Day 6
'''


import math
import unittest

from collections import defaultdict
from dataclasses import dataclass
from enum import Enum, unique
from typing import NewType, cast

EXAMPLE_FILE: str = 'example06.txt'
INPUT_FILE: str = 'input06.txt'


@unique
class Part(Enum):
    '''Part 1 or part 2'''
    PART1 = 1
    PART2 = 2


def main() -> None:
    with open(INPUT_FILE, 'r', encoding='utf-8') as f:
        text = f.read()
    print(solve(Part.PART1, text))
    print(solve(Part.PART2, text))


NodeId = NewType("NodeId", int)


@dataclass(frozen=True)
class Connection:
    '''Parsed connection data from one node to one or more others'''
    start_node: NodeId
    next_nodes: set[NodeId]


type Graph = dict[NodeId, set[NodeId]]


@dataclass(frozen=True)
class Coord:
    '''Coordinates on an X/Y grid'''
    row: int
    col: int

    def __add__(self, other: Diff) -> Coord:
        if isinstance(other, Diff):
            return Coord(self.row + other.drow, self.col + other.dcol)
        return NotImplemented

    def __sub__(self, other: Coord | Diff) -> Diff | Coord:
        if isinstance(other, Coord):
            return Diff(self.row - other.row, self.col - other.col)
        if isinstance(other, Diff):
            return Coord(self.row - other.drow, self.col - other.dcol)
        return NotImplemented

    def __str__(self) -> str:
        return f'{self.row},{self.col}'


@dataclass(frozen=True)
class Diff:
    '''Difference between two coordinates'''
    drow: int
    dcol: int

    def __add__(self, other: Coord | Diff) -> Coord | Diff:
        if isinstance(other, Coord):
            return Coord(self.drow + other.row, self.dcol + other.col)
        if isinstance(other, Diff):
            return Diff(self.drow + other.drow, self.dcol + other.dcol)
        return NotImplemented

    def __sub__(self, other: Diff) -> Diff:
        if isinstance(other, Diff):
            return Diff(self.drow - other.drow, self.dcol - other.dcol)
        return NotImplemented


@dataclass(frozen=True)
class Transformation:
    '''How to transform a :Diff: into another'''
    flip: bool
    negate_row: bool
    negate_col: bool

    @classmethod
    def all(cls) -> list[Transformation]:
        bools = [False, True]
        return [Transformation(flip, negate_row, negate_col)
                for flip in bools
                for negate_row in bools
                for negate_col in bools]


GIVEN_COORDS: list[tuple[NodeId, Coord]] = [
    (NodeId(1), Coord(47, 30)),
    (NodeId(2), Coord(29, 59)),
    (NodeId(3), Coord(56, 35)),
]

GOAL_NODE: NodeId = NodeId(2026)


def solve(part: Part, text: str) -> int | Coord:
    if part == Part.PART1:
        return solve_part1(text)
    return solve_part2(text, GIVEN_COORDS, GOAL_NODE)


def solve_part1(text: str) -> int:
    connections = parse_connections(text)
    graph = construct_graph(connections)
    middle_node = find_middle_node(graph)
    return middle_node


def solve_part2(text: str, given_coords: list[tuple[NodeId, Coord]],
                goal_node: NodeId) -> Coord:
    connections = parse_connections(text)
    graph = construct_graph(connections)
    coordinates = construct_coordinates(graph)
    return find_coord_for(coordinates, given_coords, goal_node)


def find_coord_for(coordinates: dict[NodeId, Coord],
                   given_coords: list[tuple[NodeId, Coord]],
                   goal_node: NodeId) -> Coord:
    transformation = find_compatible_transformation(coordinates, given_coords)
    first_given_node, first_given_coord = given_coords[0]
    orig_first_coord = coordinates[first_given_node]
    orig_goal_coord = coordinates[goal_node]
    orig_goal_diff = cast(Diff, orig_goal_coord - orig_first_coord)
    new_diff = apply_transformation(orig_goal_diff, transformation)
    new_coord = first_given_coord + new_diff
    # print(f'first_given_coord: {first_given_coord}')
    # print(f'orig_goal_coord:   {orig_goal_coord}')
    # print(f'orig_goal_diff:    {orig_goal_diff}')
    # print(f'new_diff:          {new_diff}')
    # print(f'new_coord:         {new_coord}')
    return new_coord


def find_compatible_transformation(coordinates: dict[NodeId, Coord],
                                   given_coords: list[tuple[NodeId, Coord]]) \
                                   -> Transformation:
    transformations = set(Transformation.all())
    first_given = given_coords[0]
    first_node = first_given[0]
    first_given_coord = first_given[1]
    first_orig_coord = coordinates[first_node]
    # print(f'given_coords:      {given_coords}')
    # print(f'first_node:        {first_node}')
    # print(f'first_given_coord: {first_given_coord}')
    # print(f'first_orig_coord:  {first_orig_coord}')
    for node, given_coord in given_coords[1:]:
        given_diff = cast(Diff, given_coord - first_given_coord)
        orig_coord = coordinates[node]
        orig_diff = cast(Diff, orig_coord - first_orig_coord)
        # print(f'\t** {first_node} -> {node}')
        # print(f'\ttransformations: {transformations}')
        # print(f'\tgiven_coord: {given_coord}')
        # print(f'\tgiven_diff:  {given_diff}')
        # print(f'\torig_diff:   {orig_diff}')
        transformations = {
            t for t in transformations
            if is_compatible_transformation(orig_diff, given_diff, t)}
        # print(f'\ttransformations: {transformations}')
        if not transformations:
            raise ValueError('No compatible transformation')
        if len(transformations) == 1:
            # print('\tOnly one valid transformation')
            break
    # print(f'Valid transformations: {transformations}')
    return next(iter(transformations))


def is_compatible_transformation(diff1: Diff, diff2: Diff,
                                 transformation: Transformation) -> bool:
    return apply_transformation(diff1, transformation) == diff2


def apply_transformation(diff: Diff, transformation: Transformation) \
        -> Diff:
    drow, dcol = diff.drow, diff.dcol
    if transformation.flip:
        drow, dcol = dcol, drow
    if transformation.negate_row:
        drow = -drow
    if transformation.negate_col:
        dcol = -dcol
    return Diff(drow, dcol)


def find_middle_node(graph: Graph) -> NodeId:
    num_nodes = len(graph)
    width = int(math.sqrt(num_nodes))
    if width * width != num_nodes:
        raise ValueError(f'There are {num_nodes} nodes, which is not a ' +
                         'square number')
    corners = set(node for node, next_nodes in graph.items()
                  if len(next_nodes) == 2)
    if len(corners) != 4:
        raise ValueError(f'Expected four corners, found {len(corners)}')
    first_corner = next(iter(corners))

    cur_node = first_corner
    prev_nodes: set[NodeId] = set()
    for _ in range(width // 2):
        next_node, neighbor_nodes = find_next_node(graph, cur_node, prev_nodes)
        cur_node = next_node
        prev_nodes = neighbor_nodes
    return cur_node


def find_next_node(graph: Graph, cur_node: NodeId, prev_nodes: set[NodeId]) \
        -> tuple[NodeId, set[NodeId]]:
    # print(f'find_next_node(graph, {cur_node}, {prev_nodes})')
    neighbor_nodes = graph[cur_node]
    # print(f'\tneighbor_nodes: {neighbor_nodes}')
    neighbor_nodes.difference_update(prev_nodes)
    # print(f'\tneighbor_nodes: {neighbor_nodes}')
    if len(neighbor_nodes) != 2:
        raise ValueError('Expected two non-previous neighbors, found ' +
                         f'{len(neighbor_nodes)}')
    neighbor_node1, neighbor_node2 = list(neighbor_nodes)
    # print(f'\tneighbor_node1: {neighbor_node1}')
    # print(f'\tneighbor_node2: {neighbor_node2}')
    neighbor_node1_neighbors = graph[neighbor_node1]
    neighbor_node2_neighbors = graph[neighbor_node2]
    # print(f'\tneighbor_node1_neighbors: {neighbor_node1_neighbors}')
    # print(f'\tneighbor_node2_neighbors: {neighbor_node2_neighbors}')
    next_nodes = set(neighbor_node1_neighbors)
    # print(f'\tnext_nodes: {next_nodes}')
    next_nodes.intersection_update(neighbor_node2_neighbors)
    # print(f'\tnext_nodes: {next_nodes}')
    next_nodes.remove(cur_node)
    # print(f'\tnext_nodes: {next_nodes}')
    if len(next_nodes) != 1:
        raise ValueError('Expected one neighbor in common, found ' +
                         f'{len(next_nodes)}')
    next_node = next(iter(next_nodes))
    return next_node, neighbor_nodes


def construct_coordinates(graph: Graph) -> dict[NodeId, Coord]:
    num_nodes = len(graph)
    width = int(math.sqrt(num_nodes))
    # print(f'Width: {width}')
    if width * width != num_nodes:
        raise ValueError(f'There are {num_nodes} nodes, which is not a ' +
                         'square number')
    corners = set(node for node, next_nodes in graph.items()
                  if len(next_nodes) == 2)
    if len(corners) != 4:
        raise ValueError(f'Expected four corners, found {len(corners)}')
    first_corner = next(iter(corners))

    # Fill first row...
    node_to_coord: dict[NodeId, Coord] = {}
    coord_to_node: dict[Coord, NodeId] = {}
    coord = Coord(0, 0)
    node_to_coord[first_corner] = coord
    coord_to_node[Coord(0, 0)] = first_corner
    # print(f'first_corner -> {node_to_coord}')
    # print('== First row ==')
    cur_node = first_corner
    for col_index in range(1, width):
        # print(f'\tcur_node: {cur_node}, ' +
        #       f'neighbors of cur_node: {graph[cur_node]}')
        next_node = next(node for node in graph[cur_node]
                         if node not in node_to_coord and
                         len(graph[node]) < 4)
        coord = Coord(0, col_index)
        node_to_coord[next_node] = coord
        coord_to_node[coord] = next_node
        # print(f'\tcur_node: {cur_node}, next_node: {next_node}, ' +
        #       f'node_to_coord: {node_to_coord}')
        cur_node = next_node

    # print('== Remaining rows ==')
    for row_index in range(1, width):
        # print(f'\tRow {row_index}')
        for col_index in range(width):
            # print(f'\t\tCol {col_index}')
            # print(f'\t\t\tnode_to_coord: {node_to_coord}')
            # print(f'\t\t\tcoord_to_node: {coord_to_node}')
            above_coord = Coord(row_index - 1, col_index)
            # print(f'\t\t\tabove_coord: {above_coord}')
            above_node = coord_to_node[above_coord]
            # print(f'\t\t\tabove_node: {above_node}')
            # print(f'\t\t\t{above_node} neighbors: {graph[above_node]}')
            # neighbors_not_in_node_to_coord = [
            #     n for n in graph[above_node] if
            #     n not in node_to_coord]
            # print(f'\t\t\t{above_node} neighbors not in node_to_coord: ' +
            #       f'{neighbors_not_in_node_to_coord}')
            node = next(n for n in graph[above_node]
                        if n not in node_to_coord)
            # print(f'\t\t\tnode: {node}')
            coord = Coord(row_index, col_index)
            node_to_coord[node] = coord
            coord_to_node[coord] = node

    # Print grid
    # for row_index in range(width):
    #     for col_index in range(width):
    #         node = coord_to_node[Coord(row_index, col_index)]
    #         print(f' {node}', end='')
    #     print()
    return node_to_coord

    # first_node = first_corner
    # first_node_in_row = first_node_in_second_row
    # print('== Remaining rows ==')
    # for row_index in range(1, width):
    #     print(f'\tRow {row_index}')
    #     coords[first_node_in_row] = Coord(row_index, 0)
    #     cur_node = first_node_in_row
    #     print(f'\tfirst_node_in_row: {first_node_in_row}, ' +
    #           f'cur_node: {cur_node}, coords: {coords}')
    #     for col_index in range(1, width):
    #         print(f'\t\tCol {col_index}')
    #         print(f'\t\tcur_node: {cur_node}')
    #         print(f'\t\tgraph[{cur_node}] = {graph[cur_node]}')
    #         for node in graph[cur_node]:
    #             print(f'\t\t\tnode: {node}')
    #             if node in coords:
    #                 print(f'\t\t\t\t{node} in coords, skipping')
    #                 continue
    #             count = 0
    #             for neighbor in graph[node]:
    #                 print(f'\t\t\t\tneighbor: {neighbor}')
    #                 if neighbor in coords:
    #                     print(f'\t\t\t\t\t{neighbor} in coords, skipping')
    #                     continue
    #                 print(f'\t\t\t\t\tCount: {count} -> {count + 1}')
    #                 count += 1
    #         next_node = next(node for node in graph[cur_node]
    #                          if node not in coords and
    #                          len([neighbor for neighbor in graph[node]
    #                               if neighbor not in coords]) < 4)
    #         coords[next_node] = Coord(row_index, col_index)
    #         print(f'\t\tcur_node: {cur_node}, next_node: {next_node}, ' +
    #               f'coords: {coords}')
    #         cur_node = next_node
    #     first_node_in_row = next(node for node in graph[first_node_in_row]
    #                              if node not in coords and
    #                              len([neighbor for neighbor in graph[node]
    #                                   if neighbor not in coords]) < 4)

    # return coords

# def construct_coordinates(graph: Graph) -> dict[NodeId, Coord]:
#     num_nodes = len(graph)
#     width = int(math.sqrt(num_nodes))
#     print(f'Width: {width}')
#     if width * width != num_nodes:
#         raise ValueError(f'There are {num_nodes} nodes, which is not a ' +
#                          'square number')
#     corners = set(node for node, next_nodes in graph.items()
#                   if len(next_nodes) == 2)
#     if len(corners) != 4:
#         raise ValueError(f'Expected four corners, found {len(corners)}')
#     first_corner = next(iter(corners))
#     adjacent_to_first_corner = graph[first_corner]
#     [next_node_in_first_row, first_node_in_next_row] = \
#         list(adjacent_to_first_corner)

#     max_distance = 2 * (width - 1)
#     dist_to_nodes = defaultdict(list)
#     dist_to_nodes[0].append(first_corner)

#     coords: dict[NodeId, Coord] = {}
#     coords[first_corner] = Coord(0, 0)
#     coords[next_node_in_first_row] = Coord(0, 1)
#     coords[first_node_in_next_row] = Coord(1, 0)
#     nodes = list(adjacent_to_first_corner)
#     print(f'First corner: {first_corner}')
#     for distance in range(1, max_distance):
#         print(f'=== Distance {distance} ===')
#         # Fill in first row node later
#         next_nodes: list[NodeId | None] = [None]
#         for row, (node1, node2) in enumerate(zip(nodes, nodes[1:])):
#             adjacent_nodes = [n for n in graph[node1] & graph[node2]
#                               if n not in coords]
#             print(f'\tNode {node1} and {node2} adjacent to: '
#                   f'{adjacent_nodes}')
#             adjacent_node = adjacent_nodes[0]
#             # vvv This is wrong after halfway
#             col = distance - row + 1
#             coords[adjacent_node] = Coord(row, col)
#             next_nodes.append(adjacent_node)

#         if distance >= width - 1:
#             print('Not adding first/last adjacent nodes, ' +
#                   f'distance = {distance} >= {width} = width')
#             nodes = next_nodes[1:]
#             continue

#         first_node, last_node = nodes[0], nodes[-1]

#         adjacent_to_first_node = [n for n in
#                                   graph[first_node] - {next_nodes[1]}
#                                   if n not in coords][0]
#         next_nodes[0] = adjacent_to_first_node
#         coords[adjacent_to_first_node] = Coord(0, distance)
#         print(f'\tAdjacent to first node: {adjacent_to_first_node}')

#         adjacent_to_last_node = [n for n in
#                                  graph[last_node] - {next_nodes[-1]}
#                                  if n not in coords][0]
#         next_nodes.append(adjacent_to_last_node)
#         coords[adjacent_to_last_node] = Coord(distance, 0)
#         print(f'\tAdjacent to last node: {adjacent_to_last_node}')

#         nodes = next_nodes
#     return coords


# def construct_coordinates(graph: Graph) -> dict[NodeId, Coord]:
#     num_nodes = len(graph)
#     width = int(math.sqrt(num_nodes))
#     if width * width != num_nodes:
#         raise ValueError(f'There are {num_nodes} nodes, which is not a ' +
#                          'square number')
#     corners = set(node for node, next_nodes in graph.items()
#                   if len(next_nodes) == 2)
#     if len(corners) != 4:
#         raise ValueError(f'Expected four corners, found {len(corners)}')
#     first_corner = next(iter(corners))
#     adjacent_to_first_corner = graph[first_corner]

#     node_to_coord: dict[NodeId, Coord] = {}
#     first_node_in_cur_row = first_corner
#     [_, first_node_in_next_row] = list(adjacent_to_first_corner)
#     for row_index in range(width):
#         first_node_in_cur_row = construct_coordinates_for_row\
#             (graph, node_to_coord, first_node_in_cur_row,
#              first_node_in_next_row, row_index)


# def construct_coordinates_for_row(
#         graph: Graph, node_to_coord: dict[NodeId, Coord],
#         first_node_in_cur_row: NodeId, first_node_in_next_row: NodeId,
#         row_index: int) -> NodeId:
#     num_nodes = len(graph)
#     width = int(math.sqrt(num_nodes))
#     cur_node = first_node_in_cur_row
#     for col_index in range(width):
#         next_nodes = set(next_node for next_node in graph[cur_node]
#                          if next_node not in node_to_coord)
#
#     for _ in range(width):
#         pass

def construct_graph(connections: list[Connection]) -> Graph:
    graph = defaultdict(set)
    for connection in connections:
        start_node = connection.start_node
        for next_node in connection.next_nodes:
            graph[start_node].add(next_node)
            graph[next_node].add(start_node)
    return dict(graph)


def parse_connections(text: str) -> list[Connection]:
    return [parse_connection(line) for line in text.splitlines() if line]


def parse_connection(line: str) -> Connection:
    start_node_str, next_nodes_str = line.split('-')
    start_node = NodeId(int(start_node_str))
    next_nodes_strs = next_nodes_str.split(',')
    next_nodes = set(NodeId(int(next_node_str))
                     for next_node_str in next_nodes_strs)
    return Connection(start_node, next_nodes)


class Test(unittest.TestCase):
    '''Test 2026 day 6'''

    def test_examples_part1(self) -> None:
        with open(EXAMPLE_FILE, 'r', encoding='utf-8') as f:
            text = f.read()
        self.assertEqual(solve_part1(text), 6)

    def test_example_part2(self) -> None:
        with open(EXAMPLE_FILE, 'r', encoding='utf-8') as f:
            text = f.read()
        given_coords = [
            (NodeId(1), Coord(11, 20)),
            (NodeId(2), Coord(10, 22)),
            (NodeId(3), Coord(12, 20)),
        ]
        goal_node = NodeId(7)
        self.assertEqual(solve_part2(text, given_coords, goal_node),
                         Coord(12, 22))


if __name__ == '__main__':
    unittest.main(exit=False)
    main()
