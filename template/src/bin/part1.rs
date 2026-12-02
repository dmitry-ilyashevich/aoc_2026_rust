use anyhow::{Context, Result};
use {{crate_name}}::part1::process;

fn main() -> Result<()> {
    let file = std::fs::read_to_string("input.txt").context("read input.txt")?;
    let result = process(&file).context("process part 1")?;

    println!("{result}");

    Ok(())
}
