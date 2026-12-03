fn solve_part_1(input: &[&[u8]]) -> u32 {
    let length = input.len();
    let mut total = 0;

    for row in 0..length - 1 {
        for col in 0..length - 1 {
            if input[row][col] != b'#' {
                continue;
            }

            for k in 1..(length - row).min(length - col) {
                if input[row + k][col] == b'#'
                    && input[row][col + k] == b'#'
                    && input[row + k][col + k] == b'#'
                {
                    total += 1;
                }
            }
        }
    }

    total
}

fn solve_part_2(input: &[&[u8]]) -> u32 {
    let length = input.len();
    let mut total = 0;

    for row in 0..length - 1 {
        for col in 0..length {
            if input[row][col] != b'#' {
                continue;
            }

            for i in 1..length - row {
                for j in 0..length - col {
                    if col < i || col + j < i || row + i + j >= length {
                        continue;
                    }

                    if input[row + i][col + j] == b'#'
                        && input[row + j][col - i] == b'#'
                        && input[row + i + j][col + j - i] == b'#'
                    {
                        total += 1;
                    }
                }
            }
        }
    }

    total
}

const INPUT: &str = include_str!("../input.txt");

fn main() {
    let map: Vec<&[u8]> = INPUT.lines().map(str::as_bytes).collect();

    println!("Solution to part 1: {}", solve_part_1(&map));
    println!("Solution to part 2: {}", solve_part_2(&map));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution_part_1() {
        assert_eq!(
            solve_part_1(&[
                ".##..".as_bytes(),
                ".##.#".as_bytes(),
                ".....".as_bytes(),
                "#.##.".as_bytes(),
                "..##.".as_bytes(),
            ]),
            2
        );

        assert_eq!(
            solve_part_1(&[
                "#.#.#".as_bytes(),
                ".....".as_bytes(),
                "#.#.#".as_bytes(),
                ".....".as_bytes(),
                "#.#.#".as_bytes(),
            ]),
            5
        );

        assert_eq!(
            solve_part_1(&[
                "#####".as_bytes(),
                "#####".as_bytes(),
                "#####".as_bytes(),
                "#####".as_bytes(),
                "#####".as_bytes(),
            ]),
            30
        );
    }

    #[test]
    fn test_solution_part_2() {
        assert_eq!(
            solve_part_2(&[
                ".#...".as_bytes(),
                "....#".as_bytes(),
                ".....".as_bytes(),
                "#....".as_bytes(),
                "...#.".as_bytes(),
            ]),
            1
        );

        assert_eq!(
            solve_part_2(&[
                "..#....".as_bytes(),
                "....#..".as_bytes(),
                ".#....#".as_bytes(),
                "...#...".as_bytes(),
                "#....#.".as_bytes(),
                "..#....".as_bytes(),
                "....#..".as_bytes(),
            ]),
            6
        );

        assert_eq!(
            solve_part_2(&[
                "#######".as_bytes(),
                "#######".as_bytes(),
                "#######".as_bytes(),
                "#######".as_bytes(),
                "#######".as_bytes(),
                "#######".as_bytes(),
                "#######".as_bytes(),
            ]),
            196
        );
    }
}
