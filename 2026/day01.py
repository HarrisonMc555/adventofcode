#!/usr/bin/env python

'''
Advent of Code 2026 Day 1
'''


import unittest

from enum import Enum, unique
from collections.abc import Iterable
from collections import Counter
from typing import TextIO


EXAMPLE_FILE: str = 'example01.txt'
INPUT_FILE: str = 'input01.txt'

NUM_MOST_COMMON_IDS: int = 3
NUM_LEAST_COMMON_IDS: int = 3


@unique
class Part(Enum):
    '''Part 1 or part 2'''
    PART1 = 1
    PART2 = 2


def main() -> None:
    print(solve(Part.PART1, INPUT_FILE))
    print(solve(Part.PART2, INPUT_FILE))


def solve(part: Part, filename: str) -> int:
    with open(filename, 'r', encoding='utf-8') as f:
        ids = parse_ids(f)
    if part == Part.PART1:
        return solve_part1(ids)
    return solve_part2(ids)


def solve_part1(ids: Iterable[int]) -> int:
    most_common_ids = find_most_common_ids(ids, NUM_MOST_COMMON_IDS)
    return product(most_common_ids)


def solve_part2(ids: Iterable[int]) -> int:
    least_common_ids = find_least_common_ids(ids, NUM_LEAST_COMMON_IDS)
    return product(least_common_ids)


def parse_ids(file: TextIO) -> list[int]:
    return [int(line) for line in file.readlines()]


def find_most_common_ids(ids: Iterable[int], num_ids: int) -> list[int]:
    return find_ids_by_frequency(ids, num_ids, Frequency.MOST_COMMON)


def find_least_common_ids(ids: Iterable[int], num_ids: int) -> list[int]:
    return find_ids_by_frequency(ids, num_ids, Frequency.LEAST_COMMON)


@unique
class Frequency(Enum):
    '''Choose the most or least frequent IDs'''
    MOST_COMMON = 1
    LEAST_COMMON = 2


def find_ids_by_frequency(ids: Iterable[int], num_ids: int,
                          frequency: Frequency) -> list[int]:
    counter = Counter(ids)
    items = list(counter.items())
    reverse = frequency == Frequency.MOST_COMMON
    items.sort(key=lambda item: item[1], reverse=reverse)
    return [id for id, _ in items][:num_ids]


def product(nums: Iterable[int]) -> int:
    result = 1
    for num in nums:
        result *= num
    return result


class Test(unittest.TestCase):
    '''Test 2026 day 1'''

    def test_example_part1(self) -> None:
        result = solve(Part.PART1, EXAMPLE_FILE)
        self.assertEqual(result, 186276)

    def test_example_part2(self) -> None:
        result = solve(Part.PART2, EXAMPLE_FILE)
        self.assertEqual(result, 193050)


if __name__ == '__main__':
    unittest.main(exit=False)
    main()
