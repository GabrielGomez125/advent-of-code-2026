fn min_to_print(barcode: &str) -> usize {
    let bytes = barcode.as_bytes();

    (1..=bytes.len())
        .find(|&len| {
            let mut slots = vec![b'?'; len];

            bytes.iter().enumerate().all(|(i, &ch)| {
                if ch == b'?' {
                    return true;
                }

                let slot = &mut slots[i % len];

                if *slot == b'?' {
                    *slot = ch;
                    true
                } else {
                    *slot == ch
                }
            })
        })
        .expect("Every barcode should find a solution eventually")
}

fn solve_part_1(barcodes: &[&str]) -> usize {
    barcodes.iter().map(|&barcode| min_to_print(barcode)).sum()
}

fn solve_part_2(barcodes: &[&str]) -> usize {
    let mut combined = String::new();

    for &barcode in barcodes.iter() {
        combined.push_str(barcode);
    }

    min_to_print(&combined)
}

fn main() {
    let barcodes: Vec<&str> = include_str!("../input.txt").lines().collect();

    println!("Solution to part 1: {}", solve_part_1(&barcodes));
    println!("Solution to part 2: {}", solve_part_2(&barcodes));
}

#[cfg(test)]
mod tests {
    use super::*;

    const BARCODES: [&str; 6] = [
        "rgbrgbrgbr",
        "?rv",
        "o??v???y",
        "??bg?v??",
        "??b?????",
        "???",
    ];

    #[test]
    fn test_min_to_print() {
        const MINS: [usize; 6] = [3, 2, 5, 4, 1, 1];

        for (&barcode, &min) in BARCODES.iter().zip(MINS.iter()) {
            assert_eq!(min_to_print(barcode), min);
        }
    }

    #[test]
    fn test_solution_part_1() {
        assert_eq!(solve_part_1(&BARCODES), 16);
    }

    #[test]
    fn test_solution_part_2() {
        assert_eq!(
            solve_part_2(&[
                "rro??", "?g", "?g???", "??r?????", "??g?", "??", "yy?v?o", "???v", "b?g??",
                "?y??v?or", "????r?o", "??", "?????", "?r??v?r",
            ]),
            16
        )
    }
}
