//! How long the tables take to build and a solve takes, on this machine.
//! Run: cargo run --release --example bench3

use std::time::Instant;

use cubesolver::cube::Cube;
use cubesolver::notation::parse_moves;
use cubesolver::three::{SolveOptions, Tables, solve};

fn main() {
    let started = Instant::now();
    let tables = Tables::new();
    println!("tables built in {:.0} ms", started.elapsed().as_secs_f64() * 1000.0);

    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/scrambles3.json");
    let text = std::fs::read_to_string(path).unwrap();
    let (mut times, mut lengths) = (Vec::new(), Vec::new());
    for line in text.lines().filter(|l| l.contains("\"scramble\"")) {
        let scramble = line.split('"').nth(3).unwrap();
        let mut cube = Cube::solved(3);
        cube.apply_all(&parse_moves(scramble, 3).unwrap());
        let started = Instant::now();
        let moves = solve(&tables, &cube.to_string(), SolveOptions::default()).unwrap();
        times.push(started.elapsed().as_secs_f64() * 1000.0);
        lengths.push(moves.len());
    }
    let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
    let lengths_f: Vec<f64> = lengths.iter().map(|&l| l as f64).collect();
    println!(
        "{} solves: mean {:.2} ms, max {:.2} ms, mean length {:.1}, longest {}",
        times.len(),
        mean(&times),
        times.iter().cloned().fold(0.0, f64::max),
        mean(&lengths_f),
        lengths.iter().max().unwrap()
    );
}
