pub mod part1;
pub mod part2;

use pathfinding::prelude::dijkstra_all;
use std::collections::{HashMap, HashSet};

pub type Graph = HashMap<u64, HashSet<u64>>;
pub type Point = (i64, i64);

pub fn parse(input: &str) -> Graph {
    let mut g: Graph = HashMap::new();
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let (a, rest) = line.split_once('-').expect("expected format `id-a,b,c`");
        let a: u64 = a.trim().parse().expect("invalid id");
        g.entry(a).or_default();
        for b in rest.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            let b: u64 = b.parse().expect("invalid neighbour id");
            g.entry(a).or_default().insert(b);
            g.entry(b).or_default().insert(a);
        }
    }
    g
}

fn distances(g: &Graph, start: u64) -> HashMap<u64, i64> {
    let mut dist: HashMap<_, _> = dijkstra_all(&start, |v| g[v].iter().map(|&n| (n, 1)))
        .into_iter()
        .map(|(v, (_, d))| (v, d))
        .collect();
    dist.insert(start, 0);
    dist
}

/// Grid coordinates of every vertex: one corner at (0,0), an adjacent corner at (N-1,0).
/// Returns the coordinates and N-1.
pub fn local_coords(g: &Graph) -> (HashMap<u64, Point>, i64) {
    let corners: Vec<u64> = g
        .iter()
        .filter(|(_, n)| n.len() == 2)
        .map(|(&v, _)| v)
        .collect();
    assert_eq!(corners.len(), 4, "a square grid must have 4 corners");

    let d0 = distances(g, corners[0]);
    // An adjacent corner is closer (N-1) than the opposite one (2(N-1)).
    let c1 = *corners[1..].iter().min_by_key(|c| d0[c]).unwrap();
    let side = d0[&c1];
    let d1 = distances(g, c1);

    // a = x + y, b = (side - x) + y
    let coords = g
        .keys()
        .map(|v| {
            let (a, b) = (d0[v], d1[v]);
            (*v, ((a - b + side) / 2, (a + b - side) / 2))
        })
        .collect();
    (coords, side)
}

pub fn middle(g: &Graph) -> u64 {
    let (coords, side) = local_coords(g);
    let m = (side / 2, side / 2);
    coords
        .into_iter()
        .find(|&(_, p)| p == m)
        .expect("grid centre")
        .0
}

/// The 8 orientations of a square: rotations and reflections.
const ORIENTATIONS: [fn(Point) -> Point; 8] = [
    |(x, y)| (x, y),
    |(x, y)| (x, -y),
    |(x, y)| (-x, y),
    |(x, y)| (-x, -y),
    |(x, y)| (y, x),
    |(x, y)| (y, -x),
    |(x, y)| (-y, x),
    |(x, y)| (-y, -x),
];

fn sub(a: Point, b: Point) -> Point {
    (a.0 - b.0, a.1 - b.1)
}

fn manhattan((x, y): Point) -> i64 {
    x.abs() + y.abs()
}

/// Global coordinates of light `fire`, given three (light → target point) pairs:
/// `global = t1 + s · A · (local - l1)`, where `A` is one of the 8 orientations.
pub fn fire_coords(g: &Graph, targets: [(u64, Point); 3], fire: u64) -> Point {
    let (coords, _) = local_coords(g);
    let (l1, t1) = (coords[&targets[0].0], targets[0].1);

    // Orientations preserve Manhattan length, so the grid step is the ratio of lengths.
    let s = manhattan(sub(targets[1].1, t1)) / manhattan(sub(coords[&targets[1].0], l1));

    let apply = |a: fn(Point) -> Point, v: u64| {
        let (dx, dy) = a(sub(coords[&v], l1));
        (t1.0 + s * dx, t1.1 + s * dy)
    };

    let a = ORIENTATIONS
        .into_iter()
        .find(|&a| targets.iter().all(|&(v, t)| apply(a, v) == t))
        .expect("no matching orientation");
    apply(a, fire)
}
