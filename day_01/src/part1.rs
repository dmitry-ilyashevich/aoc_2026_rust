use anyhow::{Context, Result, anyhow};
use std::collections::HashMap;
pub fn process(input: &str) -> Result<String> {
    let mut results: HashMap<&str, usize> = HashMap::default();

    for line in input.lines() {
        results
            .entry(line)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }

    let mut results = results.iter().collect::<Vec<_>>();

    if results.len() < 3 {
        return Err(anyhow!("need at least 3 distinct values"));
    }

    results.sort_by_key(|&(_, &count)| std::cmp::Reverse(count));

    let a = results
        .first()
        .ok_or_else(|| anyhow!("No results found"))?
        .0
        .parse::<usize>()
        .context("Failed to parse number")?;
    let b = results
        .get(1)
        .ok_or_else(|| anyhow!("No results found"))?
        .0
        .parse::<usize>()
        .context("Failed to parse number")?;
    let c = results
        .get(2)
        .ok_or_else(|| anyhow!("No results found"))?
        .0
        .parse::<usize>()
        .context("Failed to parse number")?;

    Ok((a * b * c).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> Result<()> {
        let input = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
        assert_eq!("186276", process(input)?);
        Ok(())
    }
}
