#!/usr/bin/env python

'''
Advent of Code 2026 Day 4
'''


import unittest

from enum import Enum, unique
from typing import TextIO


EXAMPLE_FILE: str = 'example04.txt'
EXAMPLE_FILE_PART_2: str = 'example04_part2.txt'
INPUT_FILE: str = 'input04.txt'

WILDCARD = '?'
DEFAULT_COLOR = 'r'


@unique
class Part(Enum):
    '''Part 1 or part 2'''
    PART1 = 1
    PART2 = 2


def main() -> None:
    print(solve(Part.PART1, INPUT_FILE))
    print(solve(Part.PART2, INPUT_FILE))


def solve(part: Part, filename: str) -> int:
    with open(filename, 'r', encoding='utf-8') as file:
        bar_codes = parse_bar_codes(file)
    if part == Part.PART1:
        return solve_part1(bar_codes)
    return solve_part2(bar_codes)


def solve_part1(lines: list[str]) -> int:
    all_instructions = [get_min_instructions(line) for line in lines]
    return sum(len(instructions) for instructions in all_instructions)


def solve_part2(lines: list[str]) -> int:
    bar_code = ''.join(lines)
    min_instructions = get_min_instructions(bar_code)
    return len(min_instructions)


def get_min_instructions(bar_code: str) -> str:
    for min_instruction_length in range(1, len(bar_code)):
        instructions = get_min_instructions_with_len(bar_code,
                                                     min_instruction_length)
        if instructions:
            return instructions
    return bar_code


def get_min_instructions_with_len(bar_code: str, length: int) -> str | None:
    instructions: list[None | str] = [None for _ in range(length)]
    for index, char in enumerate(bar_code):
        if char == WILDCARD:
            continue
        instruction_index = index % length
        previous_instruction = instructions[instruction_index]
        if previous_instruction == char:
            continue
        if previous_instruction is None:
            instructions[instruction_index] = char
        else:
            # Conflict
            return None
    clean_instructions = [char if char is not None else DEFAULT_COLOR
                          for char in instructions]
    return ''.join(clean_instructions)


def parse_bar_codes(file: TextIO) -> list[str]:
    return [bar_code.rstrip() for bar_code in file.readlines()]


class Test(unittest.TestCase):
    '''Test 2026 day 4'''

    def test_example_part1(self) -> None:
        result = solve(Part.PART1, EXAMPLE_FILE)
        self.assertEqual(result, 16)

    def test_get_min_instructions(self) -> None:
        result = get_min_instructions('rgbrgbrgbr')
        self.assertEqual(result, 'rgb')
        result = get_min_instructions('?rv')
        self.assertEqual(result, 'vr')
        result = get_min_instructions('o??v???y')
        self.assertEqual(len(result), 5)
        result = get_min_instructions('??bg?v??')
        self.assertEqual(len(result), 4)
        result = get_min_instructions('??b?????')
        self.assertEqual(len(result), 1)
        result = get_min_instructions('???')
        self.assertEqual(len(result), 1)

    def test_example_part2(self) -> None:
        result = solve(Part.PART2, EXAMPLE_FILE_PART_2)
        self.assertEqual(result, 16)


if __name__ == '__main__':
    unittest.main(exit=False)
    main()
