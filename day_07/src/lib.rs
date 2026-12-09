use std::fmt;

use anyhow::{Context, Result};

pub mod part1;
pub mod part2;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{},{}", self.x, self.y)
    }
}

/// How a location is defined by one line of the instructions.
pub enum Rule<'a> {
    /// `X is at 123,456`
    At(Point),
    /// `Y is -2,+8 from X`
    Offset(Point, &'a str),
    /// `Z is between X and Y`
    Between(&'a str, &'a str),
}

impl Rule<'_> {
    /// Names of the locations this rule refers to.
    #[must_use]
    pub fn deps(&self) -> Vec<&str> {
        match *self {
            Rule::At(_) => vec![],
            Rule::Offset(_, from) => vec![from],
            Rule::Between(a, b) => vec![a, b],
        }
    }
}

fn parse_point(s: &str) -> Result<Point> {
    let (x, y) = s.split_once(',').context("expected x,y")?;
    Ok(Point {
        x: x.parse()?,
        y: y.parse()?,
    })
}

fn parse_line(line: &str) -> Result<(&str, Rule<'_>)> {
    let (name, rest) = line.split_once(" is ").context("missing ' is '")?;
    let rule = if let Some(p) = rest.strip_prefix("at ") {
        Rule::At(parse_point(p)?)
    } else if let Some(rest) = rest.strip_prefix("between ") {
        let (a, b) = rest.split_once(" and ").context("missing ' and '")?;
        Rule::Between(a, b)
    } else {
        let (delta, from) = rest.split_once(" from ").context("unknown rule")?;
        Rule::Offset(parse_point(delta)?, from)
    };
    Ok((name, rule))
}

pub fn parse(input: &str) -> Result<Vec<(&str, Rule<'_>)>> {
    input
        .lines()
        .enumerate()
        .map(|(i, line)| parse_line(line).with_context(|| format!("line {}: {line}", i + 1)))
        .collect()
}
