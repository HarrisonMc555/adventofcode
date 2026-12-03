#!/usr/bin/env python

'''
Advent of Code 2026 Day 2
'''


import unittest

from enum import Enum, unique


INPUT_FILE: str = 'input02.txt'

WAYPOINTS = 'roygbv'


@unique
class Part(Enum):
    '''Part 1 or part 2'''
    PART1 = 1
    PART2 = 2


def main() -> None:
    with open(INPUT_FILE, 'r', encoding='utf-8') as f:
        text = f.read()
    program = text.strip()
    print(solve(Part.PART1, program))
    print(solve(Part.PART2, program))


def solve(part: Part, program: str) -> int:
    if part == Part.PART1:
        return solve_part1(program)
    return solve_part2(program)


def solve_part1(program: str) -> int:
    char_to_index = get_char_to_index(WAYPOINTS)
    num_waypoints = len(WAYPOINTS)
    cur_index = 0
    distance = 0
    for dest in program:
        dest_index = char_to_index[dest]
        travel_distance = (dest_index - cur_index) % num_waypoints
        if travel_distance == 0:
            travel_distance = num_waypoints
        # print('roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv')
        # spaces = ' ' * distance
        # print(f'{spaces}^ travels distance {travel_distance} to next ' +
        #       f'{dest} waypoint')
        distance += travel_distance
        cur_index = dest_index
    return distance


def solve_part2(program: str) -> int:
    char_to_index = get_char_to_index(WAYPOINTS)
    num_waypoints = len(WAYPOINTS)
    if not WAYPOINTS:
        return 0
    first_waypoint = WAYPOINTS[0]
    char_to_index[first_waypoint] = num_waypoints
    chars = list(program)
    chars.sort(key=lambda char: char_to_index[char], reverse=True)
    new_program = ''.join(chars)
    # print(f'{program} -> {new_program}')
    return solve_part1(new_program)


def get_char_to_index(chars: str) -> dict[str, int]:
    return {char: index for index, char in enumerate(chars)}


class Test(unittest.TestCase):
    '''Test 2026 day 2'''

    def test_examples_part1(self) -> None:
        result1 = solve(Part.PART1, 'roygbv')
        self.assertEqual(result1, 11)
        result2 = solve(Part.PART1, 'vbgyor')
        self.assertEqual(result2, 30)
        result3 = solve(Part.PART1, 'vvvvvv')
        self.assertEqual(result3, 35)

    def test_example_part2(self) -> None:
        result1 = solve(Part.PART2, 'vrvbvg')
        self.assertEqual(result1, 33)
        result2 = solve(Part.PART2, 'groovyyoyo')
        self.assertEqual(result2, 55)
        result3 = solve(Part.PART2, 'roygbvroygbvroygbv')
        self.assertEqual(result3, 103)


if __name__ == '__main__':
    unittest.main(exit=False)
    main()
