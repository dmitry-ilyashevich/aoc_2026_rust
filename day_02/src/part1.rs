use crate::Waypoint;
use anyhow::Result;

pub fn process(input: &str) -> Result<usize> {
    let (_, total) = input
        .chars()
        .filter(|c| !c.is_whitespace())
        .map(Waypoint::from)
        .fold((Waypoint::default(), 0usize), |(prev, acc), next| {
            let dist = prev.dist(&next);
            (next, acc + dist)
        });

    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> Result<()> {
        assert_eq!(16, process("obbvb")?);
        assert_eq!(11, process("roygbv")?);
        assert_eq!(30, process("vbgyor")?);
        assert_eq!(35, process("vvvvvv")?);
        Ok(())
    }
}
