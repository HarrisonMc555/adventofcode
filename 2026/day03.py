#!/usr/bin/env python

'''
Advent of Code 2026 Day 3
'''


import unittest

from enum import Enum, unique


EXAMPLE_FILE: str = 'example03.txt'
INPUT_FILE: str = 'input03.txt'

TREE_CHAR: str = '#'
GROUND_CHAR: str = '.'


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
    # print()
    # print('==== Test ====')
    # print(text)
    # print()
    grid = parse_grid(text)
    num_rows = len(grid)
    tree_indices_per_row = [get_tree_indices_for_row(grid, row_index)
                            for row_index in range(num_rows)]
    num_squares = 0
    for row_index1, tree_col_indices in enumerate(tree_indices_per_row):
        # print(f'row_index1 = {row_index1}: {tree_col_indices}')
        # done_with_row = False
        for index_index, col_index1 in enumerate(tree_col_indices):
            # if done_with_row:
            #     break
            for col_index2 in tree_col_indices[index_index + 1:]:
                width = col_index2 - col_index1
                row_index2 = row_index1 + width
                if row_index2 >= num_rows:
                    # print(f'Done with row. ')
                    # print(f'\trow_index1 = {row_index1}, ')
                    # print(f'\trow_index2 = {row_index2}, ')
                    # print(f'\tcol_index1 = {col_index1}, ')
                    # print(f'\tcol_index2 = {col_index2}, ')
                    # print(f'\twidth      = {width}')
                    # print(f'Done with row, since width {width} goes past ' +
                    #       f'the end when starting with row {row_index1} ' +
                    #       f'with {num_rows} rows ' +
                    #       f'(col_index1 = {col_index1}' +
                    #       f', col_index2 = {col_index2})')
                    # done_with_row = True
                    break
                # print(f'UL:{row_index1},{col_index1} to ' +
                #       f'UR:{row_index1},{col_index2} to ' +
                #       f'UL:{row_index2},{col_index1} to ' +
                #       f'UR:{row_index2},{col_index2}: ', end='')
                if grid[row_index2][col_index1] == Cell.TREE and \
                   grid[row_index2][col_index2] == Cell.TREE:
                    num_squares += 1
                #     print(f'Square #{num_squares}')
                # else:
                #     print('NOT a square')
    return num_squares


def solve_part2(text: str) -> int:
    # print()
    # print('==== Test ====')
    # print(text)
    # print()
    grid = parse_grid(text)
    tree_index_pairs = get_tree_index_pairs(grid)
    num_squares = 0
    for pair_index, index_pair1 in enumerate(tree_index_pairs):
        # print(f'Pair 1: {index_pair1}')
        for index_pair2 in tree_index_pairs[pair_index + 1:]:
            # print(f'\tPair 2: {index_pair2}')
            if is_square(grid, index_pair1, index_pair2):
                num_squares += 1
    # print()
    # print(f'Total squares: {num_squares}')
    # print()
    return num_squares


@unique
class Cell(Enum):
    '''A single cell in a grid'''
    TREE = 1
    GROUND = 2


def get_tree_indices_for_row(grid: list[list[Cell]], row_index: int) -> \
        list[int]:
    row = grid[row_index]
    return [col_index for col_index, cell in enumerate(row)
            if cell == Cell.TREE]


# def tree_indices_for_col(grid: list[list[Cell]], col_index: int) -> \
#         list[int]:
#     return [row_index for row_index, row in enumerate(grid)
#             if row[col_index] == Cell.TREE]


def get_tree_index_pairs(grid: list[list[Cell]]) -> \
        list[tuple[int, int]]:
    return [(row_index, col_index)
            for row_index, row in enumerate(grid)
            for col_index, cell in enumerate(row)
            if cell == Cell.TREE]


def is_square(grid: list[list[Cell]], index_pair1: tuple[int, int],
              index_pair2: tuple[int, int]) -> bool:
    if not grid:
        return False

    # skipping = lambda s: \
    #     print(f'\t\tSkipping {index_pair1} -> {index_pair2} because {s}')
    skipping = lambda s: None

    num_rows = len(grid)
    num_cols = len(grid[0])
    row_index1, col_index1 = index_pair1
    row_index2, col_index2 = index_pair2

    drow = row_index2 - row_index1
    dcol = col_index2 - col_index1

    if dcol <= 0:
        # We only want to count each square once. Since we are iterating
        # left-to-right then top-to-bottom, we will always encounter the
        # "top-left" corner first. The next corner, going clockwise, will always
        # have a coumn greater than this one. If the column was less, then the
        # corners "3" and "4" would be _above_ the first corner, thus making it
        # _not_ the top-left corner--and counting it would be double-counting a
        # square that we already found when found the _actual_ top-left corner.
        skipping(f'dcol = {dcol} <= 0')
        return False

    # This worked, but was more complicated than it needed to be.
    # drow_non_negative = drow >= 0
    # dcol_positive = dcol > 0

    # # # We need some way to only count each square once, even though the first
    # # # corner will try its next corner in both the clockwise and
    # # # counter-clockwise direction.
    # #on_negative != dcol_positive:
    # #     # print(f'Skipping {index_pair1} -> {index_pair2} because ' +
    # #     #       f'drow = {drow} (non-negative = {drow_non_negative}), ' +
    # #     #       f'dcol = {dcol} (positive = {dcol_positive})')
    # #     skipping(f'drow = {drow} (non-negative = {drow_non_negative}), ' +
    # #              f'dcol = {dcol} (positive = {dcol_positive})')
    # #     # We need some way to only count each square once, not twice
    # #     return False

    row_index3 = row_index1 + dcol
    if row_index3 < 0 or row_index3 >= num_rows:
        skipping(f'row_index3 = {row_index3}')
        return False
    col_index3 = col_index1 - drow
    if col_index3 < 0 or col_index3 >= num_cols:
        skipping(f'col_index3 = {col_index3}')
        return False
    if grid[row_index3][col_index3] != Cell.TREE:
        skipping(f'({row_index3},{col_index3}) is GROUND')
        return False

    row_index4 = row_index2 + dcol
    if row_index4 < 0 or row_index4 >= num_rows:
        skipping(f'row_index4 = {row_index4}')
        return False
    col_index4 = col_index2 - drow
    if col_index4 < 0 or col_index4 >= num_cols:
        skipping(f'col_index4 = {col_index4}')
        return False
    if grid[row_index4][col_index4] != Cell.TREE:
        skipping(f'({row_index4},{col_index4}) is GROUND')
        return False

    # print('Found square from ', end='')
    # print(f'({row_index1},{col_index1}) -> ', end='')
    # print(f'({row_index2},{col_index2}) -> ', end='')
    # print(f'({row_index4},{col_index4}) -> ', end='')
    # print(f'({row_index3},{col_index3})', end='')
    # print()

    return True


def parse_grid(text: str) -> list[list[Cell]]:
    grid = [parse_line(line) for line in text.split()]
    if not grid:
        return grid
    first_row = grid[0]
    num_cols = len(first_row)
    if not all(len(row) == num_cols for row in grid):
        raise ValueError(f'Not all rows have {num_cols} columns')
    return grid


def parse_line(line: str) -> list[Cell]:
    return [parse_char(char) for char in line]


def parse_char(char: str) -> Cell:
    if char == TREE_CHAR:
        return Cell.TREE
    if char == GROUND_CHAR:
        return Cell.GROUND
    raise ValueError(f"Invalid cell char '{char}'")


class Test(unittest.TestCase):
    '''Test 2026 day 3'''

    def test_examples_part1_one_square_maps(self) -> None:
        one_square_maps = ['''
#...#
.....
.....
.....
#...#
''', '''
.#..#
.....
.....
.#..#
.....
''', '''
.....
.....
.##..
.##..
.....
''', '''
#.###
.##.#
##.##
.#.#.
.##.#
''']
        for index, one_square_map in enumerate(one_square_maps):
            with self.subTest(case='one square map', index=index):
                self.assertEqual(solve_part1(one_square_map), 1)

    def test_examples_part1_two_square_maps(self) -> None:
        two_square_maps = ['''
#..#
.##.
.##.
#..#
''', '''
#...#
.....
..#.#
.....
#.#.#
''', '''
#...#..
.......
..#...#
.......
#...#..
.......
..#...#
''', '''
.##..
.##.#
.....
#.##.
..##.
''']
        for index, two_square_map in enumerate(two_square_maps):
            with self.subTest(case='two square map', index=index):
                self.assertEqual(solve_part1(two_square_map), 2)

    def test_examples_part1_many_square_maps(self) -> None:
        five_square_map = '''
#.#.#
.....
#.#.#
.....
#.#.#
'''
        with self.subTest(case='five square map'):
            self.assertEqual(solve_part1(five_square_map), 5)
        thirty_square_map = '''
#####
#####
#####
#####
#####
'''
        with self.subTest(case='thirty square map'):
            self.assertEqual(solve_part1(thirty_square_map), 30)

    def test_examples_part2_one_square_maps(self) -> None:
        one_square_maps = ['''
#...#
.....
.....
.....
#...#
''', '''
.#...
....#
.....
#....
...#.
''', '''
..#..
.....
#...#
.....
..#..
''', '''
....#..
.......
#......
.......
......#
.......
..#....
''']
        for index, one_square_map in enumerate(one_square_maps):
            with self.subTest(case='one square map', index=index):
                self.assertEqual(solve_part2(one_square_map), 1)

    def test_examples_part2_six_square_maps(self) -> None:
        six_square_maps = ['''
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
''', '''
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
''']
        for index, six_square_map in enumerate(six_square_maps):
            with self.subTest(case='six square map', index=index):
                self.assertEqual(solve_part2(six_square_map), 6)

    def test_examples_part2_many_square_maps(self) -> None:
        five_square_map = '''
#.###
.##.#
##.##
.#.#.
.##.#
'''
        with self.subTest(case='five square map'):
            self.assertEqual(solve_part2(five_square_map), 5)
        thirty_square_map = '''
#######
#######
#######
#######
#######
#######
#######
'''
        with self.subTest(case='thirty square map'):
            self.assertEqual(solve_part2(thirty_square_map), 196)

if __name__ == '__main__':
    unittest.main(exit=False)
    main()
