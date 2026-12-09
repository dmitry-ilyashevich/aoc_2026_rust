use std::collections::HashMap;

use anyhow::{Context, Result, bail};
use pathfinding::prelude::topological_sort;

use crate::{Point, Rule, parse};

pub fn process(input: &str) -> Result<Point> {
    let rules: HashMap<_, _> = parse(input)?.into_iter().collect();

    let order = topological_sort(&["SHOVEL"], |name| {
        rules.get(name).map_or_else(Vec::new, Rule::deps)
    })
    .map_err(|name| anyhow::anyhow!("cycle involving {name}"))?;

    let mut known: HashMap<&str, Point> = HashMap::new();
    for name in order.into_iter().rev() {
        let get = |n: &str| {
            known
                .get(n)
                .copied()
                .with_context(|| format!("{n} is undefined"))
        };
        let point = match rules
            .get(name)
            .with_context(|| format!("{name} is undefined"))?
        {
            Rule::At(p) => *p,
            Rule::Offset(d, from) => {
                let p = get(from)?;
                Point {
                    x: p.x + d.x,
                    y: p.y + d.y,
                }
            }
            Rule::Between(a, b) => {
                let (a, b) = (get(a)?, get(b)?);
                if (a.x ^ b.x) & 1 != 0 || (a.y ^ b.y) & 1 != 0 {
                    bail!("{name}: midpoint of {a} and {b} is not integer");
                }
                Point {
                    x: i32::midpoint(a.x, b.x),
                    y: i32::midpoint(a.y, b.y),
                }
            }
        };
        known.insert(name, point);
    }

    known.get("SHOVEL").copied().context("SHOVEL is undefined")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> Result<()> {
        let input = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

        assert_eq!(Point { x: 10185, y: 13797 }, process(input)?);
        Ok(())
    }
}
