pub mod part1;
pub mod part2;

use pathfinding::prelude::bfs_reach;
use std::collections::HashSet;

#[derive(Debug, Clone)]
enum Button {
    Append(String),
    Mul(u128),
    Div(u128),
    Replace(String, String),
    Oct,
    Bksp,
}

fn parse(input: &str) -> Vec<Button> {
    input
        .split(|c: char| c == '[' || c == ']' || c.is_whitespace())
        .filter(|s| !s.is_empty())
        .map(|tok| {
            if tok == "oct" {
                Button::Oct
            } else if tok == "bksp" {
                Button::Bksp
            } else if let Some(n) = tok.strip_prefix('*') {
                Button::Mul(n.parse().unwrap())
            } else if let Some(n) = tok.strip_prefix('/') {
                Button::Div(n.parse().unwrap())
            } else if let Some((a, b)) = tok.split_once("->") {
                Button::Replace(a.to_string(), b.to_string())
            } else {
                Button::Append(tok.to_string())
            }
        })
        .collect()
}

fn num(s: &str) -> u128 {
    s.parse().expect("overflow or bad number")
}

fn press(v: u128, b: &Button) -> u128 {
    match b {
        Button::Append(a) => num(&format!("{v}{a}")),
        Button::Mul(a) => v.checked_mul(*a).expect("overflow"),
        Button::Div(a) => v / a,
        Button::Replace(a, b) => num(&v.to_string().replace(a.as_str(), b)),
        Button::Oct => num(&format!("{v:o}")),
        Button::Bksp => v / 10,
    }
}

fn reachable(buttons: &[Button], presses: Option<usize>, cap: u128) -> HashSet<u128> {
    bfs_reach((0u128, presses), |&(v, left)| {
        buttons
            .iter()
            .filter(move |_| left != Some(0))
            .map(move |b| press(v, b))
            .filter(move |&nv| nv <= cap)
            .map(move |nv| (nv, left.map(|l| l - 1)))
    })
    .map(|(v, _)| v)
    .collect()
}
