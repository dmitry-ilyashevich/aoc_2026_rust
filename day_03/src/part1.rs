use anyhow::Result;

pub fn process(input: &str) -> Result<usize> {
    let mut count = 0;
    let table = input
        .lines()
        .map(|line| line.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();

    for (x, line) in table.iter().enumerate() {
        for (y, a) in line.iter().enumerate() {
            if *a == '#' {
                for (y2, b) in line.iter().enumerate().skip(y + 1) {
                    if *b == '#' {
                        let x2 = x + (y2 - y);
                        if x2 < table.len() && table[x2][y] == '#' && table[x2][y2] == '#' {
                            count += 1;
                        }
                    }
                }
            }
        }
    }

    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> Result<()> {
        assert_eq!(
            2,
            process(
                "#..#
.##.
.##.
#..#"
            )?
        );

        assert_eq!(
            5,
            process(
                "#.#.#
.....
#.#.#
.....
#.#.#"
            )?
        );
        Ok(())
    }
}
