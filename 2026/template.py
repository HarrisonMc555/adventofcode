#!/usr/bin/env python

'''
Advent of Code 2026 Day %DAYX%
'''


import unittest

from enum import Enum, unique


EXAMPLE_FILE: str = 'example%DAY0X%.txt'
INPUT_FILE: str = 'input%DAY0X%.txt'


@unique
class Part(Enum):
    '''Part 1 or part 2'''
    PART1 = 1
    PART2 = 2


def main() -> None:
    with open(INPUT_FILE, 'r', encoding='utf-8') as f:
        text = f.read()
    print(solve(Part.PART1, text))
    # print(solve(Part.PART2, text))


def solve(part: Part, text: str) -> int:
    if part == Part.PART1:
        return solve_part1(text)
    return solve_part2(text)


def solve_part1(text: str) -> int:
    raise NotImplementedError('Part 1')


def solve_part2(text: str) -> int:
    raise NotImplementedError('Part 2')


class Test(unittest.TestCase):
    '''Test 2026 day %DAYX%'''

    @unittest.skip('Not yet implemented')
    def test_examples_part1(self) -> None:
        pass

    @unittest.skip('Not yet implemented')
    def test_example_part2(self) -> None:
        pass


if __name__ == '__main__':
    unittest.main(exit=False)
    main()
