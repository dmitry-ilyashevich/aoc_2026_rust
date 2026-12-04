use crate::fits;
use anyhow::Result;

pub fn process(input: &str) -> Result<usize> {
    let count = input.lines().fold(0, |acc, line| {
        let chars = line.as_bytes();

        let smalest_period = (1..=chars.len())
            .find(|&period| fits(&chars, period))
            .unwrap_or(1); // empty line will return 1 as period

        acc + smalest_period
    });

    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> Result<()> {
        let input = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

        assert_eq!(16, process(input)?);
        assert_eq!(
            16,
            process("rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r")?
        );

        Ok(())
    }
}
