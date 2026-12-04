fn distance(from: char, to: char) -> u8 {
    let start = match from {
        'r' => "oygbvr",
        'o' => "ygbvro",
        'y' => "gbvroy",
        'g' => "bvroyg",
        'b' => "vroygb",
        'v' => "roygbv",
        _ => panic!("from must be in \"roygbv\""),
    };

    start
        .chars()
        .enumerate()
        .find(|&(_, ch)| ch == to)
        .map(|(i, _)| i as u8 + 1)
        .expect("to must be in \"roygbv\"")
}

fn solve_part_1(program: &str) -> u32 {
    let mut curr = 'r';
    let mut total = 0;

    for ch in program.chars() {
        total += distance(curr, ch) as u32;
        curr = ch;
    }

    total
}

fn solve_part_2(program: &str) -> u32 {
    let mut curr = 'r';
    let mut total = 0;
    let mut remaining: Vec<char> = program.chars().collect();

    while !remaining.is_empty() {
        let mut max_i = 0;
        let mut max_distance = 0;

        for (i, &ch) in remaining.iter().enumerate() {
            let distance = distance(curr, ch);

            if distance > max_distance {
                max_i = i;
                max_distance = distance;
            }
        }

        curr = remaining[max_i];
        total += max_distance as u32;
        remaining.remove(max_i);
    }

    total
}

fn main() {
    const INPUT: &str = include_str!("../input.txt");

    println!("Solution to part 1: {}", solve_part_1(INPUT));
    println!("Solution to part 2: {}", solve_part_2(INPUT));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_distance() {
        assert_eq!(distance('r', 'o'), 1);
        assert_eq!(distance('o', 'b'), 3);
        assert_eq!(distance('b', 'b'), 6);
        assert_eq!(distance('b', 'v'), 1);
        assert_eq!(distance('v', 'b'), 5);
    }

    #[test]
    fn test_solution_part_1() {
        assert_eq!(solve_part_1("roygbv"), 11);
        assert_eq!(solve_part_1("vbgyor"), 30);
        assert_eq!(solve_part_1("vvvvvv"), 35);
    }

    #[test]
    fn test_solution_part_2() {
        assert_eq!(solve_part_2("groovyyoyo"), 55);
        assert_eq!(solve_part_2("roygbvroygbvroygbv"), 103);
    }
}
