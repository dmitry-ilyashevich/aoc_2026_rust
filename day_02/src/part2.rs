use crate::Waypoint;
use anyhow::Result;

pub fn process(input: &str) -> Result<usize> {
    let mut chars: Vec<char> = input
        .trim()
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();

    chars.sort_by_key(|c| match c {
        'r' => 0,
        'v' => 1,
        'b' => 2,
        'g' => 3,
        'y' => 4,
        'o' => 5,
        _ => unreachable!("invalid color"),
    });

    let (_, total) = chars.into_iter().map(Waypoint::from).fold(
        (Waypoint::default(), 0usize),
        |(prev, acc), next| {
            let dist = prev.dist(&next);
            (next, acc + dist)
        },
    );

    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> Result<()> {
        assert_eq!(32, process("rybryb")?);
        assert_eq!(33, process("vrvbvg")?);
        assert_eq!(55, process("groovyyoyo")?);
        assert_eq!(103, process("roygbvroygbvroygbv")?);
        Ok(())
    }
}
