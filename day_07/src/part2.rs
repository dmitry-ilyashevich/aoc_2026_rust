use std::collections::{BTreeMap, HashMap};

use anyhow::{Context, Result, ensure};

use crate::{Point, Rule, parse};

#[derive(Default)]
struct Equation {
    coefs: BTreeMap<usize, i128>,
    rhs: [i128; 2],
}

impl Equation {
    fn add(&mut self, var: usize, coef: i128) {
        let c = self.coefs.get(&var).copied().unwrap_or(0) + coef;
        if c == 0 {
            self.coefs.remove(&var);
        } else {
            self.coefs.insert(var, c);
        }
    }

    fn eliminate(&mut self, var: usize, pivot: &Equation) {
        let Some(&c) = self.coefs.get(&var) else {
            return;
        };
        let p = pivot.coefs[&var];
        for v in self.coefs.values_mut() {
            *v *= p;
        }
        for (&k, &v) in &pivot.coefs {
            self.add(k, -c * v);
        }
        for (r, pr) in self.rhs.iter_mut().zip(pivot.rhs) {
            *r = *r * p - pr * c;
        }
        let g = self
            .coefs
            .values()
            .chain(&self.rhs)
            .fold(0, |g, &v| gcd(g, v.abs()));
        if g > 1 {
            self.coefs
                .values_mut()
                .chain(&mut self.rhs)
                .for_each(|v| *v /= g);
        }
    }
}

fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 { a } else { gcd(b, a % b) }
}

pub fn locate(input: &str, target: &str) -> Result<Point> {
    let mut ids: HashMap<&str, usize> = HashMap::new();
    let mut id = |name| {
        let next = ids.len();
        *ids.entry(name).or_insert(next)
    };
    // pivot variable -> its equation; pivot variables appear in no other equation.
    let mut pivots: HashMap<usize, Equation> = HashMap::new();

    for (name, rule) in parse(input)? {
        let mut eq = Equation::default();
        let z = id(name);
        match rule {
            Rule::At(p) => {
                eq.add(z, 1);
                eq.rhs = [p.x.into(), p.y.into()];
            }
            Rule::Offset(d, from) => {
                eq.add(z, 1);
                eq.add(id(from), -1);
                eq.rhs = [d.x.into(), d.y.into()];
            }
            Rule::Between(a, b) => {
                eq.add(z, 2);
                eq.add(id(a), -1);
                eq.add(id(b), -1);
            }
        }

        let known: Vec<usize> = eq
            .coefs
            .keys()
            .filter(|k| pivots.contains_key(k))
            .copied()
            .collect();
        for k in known {
            eq.eliminate(k, &pivots[&k]);
        }
        let Some(&var) = eq.coefs.keys().next() else {
            ensure!(eq.rhs == [0, 0], "{name}: contradicts earlier instructions");
            continue;
        };
        for other in pivots.values_mut() {
            other.eliminate(var, &eq);
        }
        pivots.insert(var, eq);
    }

    let var = ids
        .get(target)
        .with_context(|| format!("{target} is never mentioned"))?;
    let eq = pivots
        .get(var)
        .filter(|eq| eq.coefs.len() == 1)
        .with_context(|| format!("{target} is not determined"))?;
    let c = eq.coefs[var];
    ensure!(
        eq.rhs.iter().all(|r| r % c == 0),
        "{target} is not an integer point"
    );
    Ok(Point {
        x: (eq.rhs[0] / c).try_into()?,
        y: (eq.rhs[1] / c).try_into()?,
    })
}

pub fn process(input: &str) -> Result<Point> {
    locate(input, "X")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rules_used_backwards() -> Result<()> {
        // Q only appears on the right-hand side: Q = 2*B - A = 4,8.
        let input = "A is at 0,0
B is between A and Q
B is at 2,4
X is +1,+1 from Q";

        assert_eq!(Point { x: 5, y: 9 }, process(input)?);
        Ok(())
    }

    #[test]
    fn test_needs_elimination() -> Result<()> {
        // P = Q + 2 and M = (P + Q) / 2 = Q + 1, so Q = 4,5.
        let input = "M is between P and Q
P is +2,+0 from Q
M is at 5,5
X is +0,+0 from Q";

        assert_eq!(Point { x: 4, y: 5 }, process(input)?);
        Ok(())
    }
}
