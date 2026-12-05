#!/usr/bin/env python

'''
Advent of Code 2026 Day 5
'''


import re
import unittest

from dataclasses import dataclass
from enum import Enum, unique
from typing import final, assert_never


INPUT_FILE: str = 'input05.txt'

COMMAND_RE: re.Pattern = re.compile(r'\[([^]]*)\]')
APPEND_RE: re.Pattern = re.compile(r'(\d+)')
MULTIPLY_RE: re.Pattern = re.compile(r'\*(\d+)')
DIVIDE_RE: re.Pattern = re.compile(r'/(\d+)')
REPLACE_RE: re.Pattern = re.compile(r'(\d+)->(\d+)')
OCT_RE: re.Pattern = re.compile(r'oct')
BKSP_RE: re.Pattern = re.compile(r'bksp')

MAX_NUM_BUTTON_PRESSES: int = 3
MAX_VALUE: int = 9999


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


def solve(part: Part, text: str) -> int:
    if part == Part.PART1:
        return solve_part1(text)
    return solve_part2(text)


def solve_part1(text: str) -> int:
    commands = parse_commands(text)
    all_possible_numbers = find_all_possible_numbers(
        commands, max_presses=MAX_NUM_BUTTON_PRESSES)
    return sum(all_possible_numbers)


def solve_part2(text: str) -> int:
    commands = parse_commands(text)
    all_possible_numbers = find_all_possible_numbers(
        commands, max_presses=None)
    return sum(all_possible_numbers)


@final
@dataclass(frozen=True)
class Append:
    '''Append a value'''
    value: int


@final
@dataclass(frozen=True)
class Multiply:
    '''Multiply by a value'''
    value: int


@final
@dataclass(frozen=True)
class Divide:
    '''Divide by a value'''
    value: int


@final
@dataclass(frozen=True)
class Replace:
    '''Replace values with another value'''
    from_value: int
    to_value: int


@final
@dataclass(frozen=True)
class Oct:
    '''Convert to octal'''


@final
@dataclass(frozen=True)
class Bksp:
    '''Remove rightmost digit'''


Command = Append | Multiply | Divide | Replace | Oct | Bksp


def find_all_possible_numbers(commands: list[Command],
                              max_presses: int | None) -> list[int]:
    value_to_steps: dict[int, list[Command]] = {0: []}
    num_presses = 0
    while True:
        num_presses += 1
        if max_presses is not None and num_presses > max_presses:
            break
        already_reached: set[int] = set()
        all_next_values_to_steps: dict[int, list[Command]] = {}
        for command in commands:
            next_values_to_steps = \
                find_all_possible_numbers_from(value_to_steps,
                                               already_reached, command)
            all_next_values_to_steps.update(next_values_to_steps)
            already_reached.update(next_values_to_steps.keys())
        if not all_next_values_to_steps:
            break
        value_to_steps.update(all_next_values_to_steps)
    # for value, steps in sorted(value_to_steps.items()):
    #     print(f'{value}: {''.join(string(step) for step in steps)}')
    return list(value_to_steps.keys())


def find_all_possible_numbers_from(
        value_to_steps: dict[int, list[Command]], already_reached: set[int],
        command: Command) -> \
        dict[int, list[Command]]:
    next_values_to_steps: dict[int, list[Command]] = {}
    for value, steps in value_to_steps.items():
        next_value = run(command, value)
        if next_value not in value_to_steps and \
           next_value not in already_reached:
            next_values_to_steps[next_value] = steps + [command]
    return next_values_to_steps


def run(command: Command, value: int) -> int:
    next_value = run_naive(command, value)
    if next_value > MAX_VALUE:
        return value
    return next_value


def run_naive(command: Command, value: int) -> int:
    match command:
        case Append(a):
            return value * 10 + a
        case Multiply(a):
            return value * a
        case Divide(a):
            return value // a
        case Replace(a, b):
            return int(str(value).replace(str(a), str(b)))
        case Oct():
            return int(f'{value:o}')
        case Bksp():
            return value // 10
        case _ as unreachable:
            assert_never(unreachable)


def string(command: Command) -> str:
    match command:
        case Append(a):
            return f'[{a}]'
        case Multiply(a):
            return f'[*{a}]'
        case Divide(a):
            return f'[/{a}]'
        case Replace(a, b):
            return f'[{a}->{b}]'
        case Oct():
            return '[oct]'
        case Bksp():
            return '[bksp]'
        case _ as unreachable:
            assert_never(unreachable)


def parse_commands(text: str) -> list[Command]:
    return [parse_command(command) for command in COMMAND_RE.findall(text)]


def parse_command(text: str) -> Command:
    if (m := APPEND_RE.fullmatch(text)) is not None:
        return Append(int(m.group(1)))
    if (m := MULTIPLY_RE.fullmatch(text)) is not None:
        return Multiply(int(m.group(1)))
    if (m := DIVIDE_RE.fullmatch(text)) is not None:
        return Divide(int(m.group(1)))
    if (m := REPLACE_RE.fullmatch(text)) is not None:
        return Replace(int(m.group(1)), int(m.group(2)))
    if (m := OCT_RE.fullmatch(text)) is not None:
        return Oct()
    if (m := BKSP_RE.fullmatch(text)) is not None:
        return Bksp()
    raise ValueError(f'Invalid command "{text}"')


class Test(unittest.TestCase):
    '''Test 2026 day 5'''

    def test_examples_part1(self) -> None:
        text = '[9] [*9] [/2] [1->9] [oct] [bksp]'
        self.assertEqual(solve_part1(text), 4268)

    def test_example_part2(self) -> None:
        text = '[9] [*9] [/2] [1->9] [oct] [bksp]'
        self.assertEqual(solve_part2(text), 35332647)


if __name__ == '__main__':
    unittest.main(exit=False)
    main()
