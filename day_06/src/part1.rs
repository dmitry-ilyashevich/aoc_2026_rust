use crate::{middle, parse};
use anyhow::Result;

pub fn process(input: &str) -> Result<u64> {
    let result = middle(&parse(input));

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> Result<()> {
        let input = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

        assert_eq!(6, process(input)?);
        Ok(())
    }
}
