use anyhow::Result;

use crate::{parse, reachable};

pub fn process(input: &str) -> Result<u128> {
    let result = reachable(&parse(input), Some(3), u128::MAX)
        .into_iter()
        .sum();

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> Result<()> {
        assert_eq!(4268, process("[9] [*9] [/2] [1->9] [oct] [bksp]")?);

        Ok(())
    }
}
