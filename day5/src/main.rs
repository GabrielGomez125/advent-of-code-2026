use std::{collections::HashSet, convert::Infallible, str::FromStr};

#[derive(Debug, Clone, Copy)]
enum Button {
    Append(u8),
    Multiply(u8),
    Divide(u8),
    Replace(u8, u8),
    Octal,
    Backspace,
}

impl FromStr for Button {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let bytes = s.as_bytes();

        let result = match bytes[1] {
            b'*' => Button::Multiply(bytes[2] - b'0'),
            b'/' => Button::Divide(bytes[2] - b'0'),
            b'o' => Button::Octal,
            b'b' => Button::Backspace,
            ch => {
                let term = ch - b'0';

                if bytes[2] == b']' {
                    Button::Append(term)
                } else {
                    Button::Replace(term, bytes[4] - b'0')
                }
            }
        };

        Ok(result)
    }
}

fn step(acc: u32, button: Button) -> u32 {
    let result = match button {
        Button::Append(term) => acc * 10 + term as u32,
        Button::Multiply(term) => acc * term as u32,
        Button::Divide(term) => acc / term as u32,
        Button::Replace(from, to) => acc
            .to_string()
            .replace(&from.to_string(), &to.to_string())
            .parse()
            .unwrap(),
        Button::Octal => format!("{:o}", acc).parse().unwrap(),
        Button::Backspace => acc / 10,
    };

    if result > 9999 { acc } else { result }
}

fn solve_part_1(buttons: &[Button]) -> u32 {
    let mut seen = HashSet::new();
    seen.insert(0);

    let mut level = vec![0];

    for _ in 0..3 {
        let mut next_level = Vec::new();

        for num in level {
            for &button in buttons {
                let next = step(num, button);

                if seen.insert(next) {
                    next_level.push(next);
                }
            }
        }

        level = next_level;
    }

    seen.iter().sum()
}

fn solve_part_2(buttons: &[Button]) -> u32 {
    let mut seen = HashSet::new();
    seen.insert(0);

    let mut stack = vec![0];

    while let Some(num) = stack.pop() {
        for &button in buttons {
            let next = step(num, button);

            if seen.insert(next) {
                stack.push(next);
            }
        }
    }

    seen.iter().sum()
}

fn main() {
    let presses: Vec<Button> = include_str!("../input.txt")
        .split(' ')
        .map(Button::from_str)
        .map(Result::unwrap)
        .collect();

    println!("Solution to part 1: {}", solve_part_1(&presses));
    println!("Solution to part 2: {}", solve_part_2(&presses));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution_part_1() {
        assert_eq!(
            solve_part_1(&[
                Button::Append(9),
                Button::Multiply(9),
                Button::Divide(2),
                Button::Replace(1, 9),
                Button::Octal,
                Button::Backspace,
            ]),
            4268
        );
    }

    #[test]
    fn test_solution_part_2() {
        assert_eq!(
            solve_part_2(&[
                Button::Append(9),
                Button::Multiply(9),
                Button::Divide(2),
                Button::Replace(1, 9),
                Button::Octal,
                Button::Backspace,
            ]),
            35332647
        );
    }
}
