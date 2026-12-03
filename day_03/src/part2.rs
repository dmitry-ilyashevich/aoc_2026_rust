use anyhow::Result;
use std::collections::HashSet;

pub fn process(input: &str) -> Result<usize> {
    let points: Vec<(i32, i32)> = input
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.chars()
                .enumerate()
                .filter(|&(_, c)| c == '#')
                .map(move |(x, _)| (x as i32, y as i32))
        })
        .collect();
    let set: HashSet<_> = points.iter().copied().collect();

    let mut count = 0;

    for &(ax, ay) in &points {
        for &(bx, by) in &points {
            if (ax, ay) == (bx, by) {
                continue;
            }

            let (rx, ry) = (-(by - ay), bx - ax);

            if set.contains(&(bx + rx, by + ry)) && set.contains(&(ax + rx, ay + ry)) {
                count += 1;
            }
        }
    }

    Ok(count / 4)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> Result<()> {
        assert_eq!(
            6,
            process(
                "..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."
            )?
        );
        assert_eq!(
            5,
            process(
                "#.###
.##.#
##.##
.#.#.
.##.#"
            )?
        );
        Ok(())
    }
}
