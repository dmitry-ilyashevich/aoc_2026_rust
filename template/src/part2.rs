use anyhow::Result;

pub fn process(input: &str) -> Result<usize> {
    let _ = input;
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> Result<()> {
        assert_eq!(0, process("")?);
        Ok(())
    }
}
