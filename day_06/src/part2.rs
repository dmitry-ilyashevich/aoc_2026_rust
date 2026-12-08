use crate::{Point, fire_coords, parse};
use anyhow::Result;

const TARGETS: [(u64, Point); 3] = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];

pub fn process(input: &str) -> Result<String> {
    let g = parse(input);
    let (x, y) = fire_coords(&g, TARGETS, 2026);

    Ok(format!("{x},{y}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fire_coords_example() {
        // 3×3 grid from the puzzle statement:
        // 4 9 2
        // 1 6 5
        // 3 8 7
        let input = "4-9,1\n9-2,6\n2-5\n1-6,3\n6-5,8\n3-8\n8-7\n5-7";
        let targets: [(u64, Point); 3] = [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))];

        assert_eq!((12, 22), fire_coords(&parse(input), targets, 7));
    }
}
