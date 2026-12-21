//! How long the 4x4 tables take to build and a 4x4 solve takes, on this machine.
//! Run: cargo run --release --example bench4

use std::time::Instant;

use cubesolver::cube::Cube;
use cubesolver::four::{Tables, solve};
use cubesolver::notation::{Face, Move};

fn scramble(seed: u64) -> Cube {
    let mut state = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
    let mut cube = Cube::solved(4);
    for _ in 0..40 {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let r = (state >> 33) as usize;
        let layers = [(1, 1), (2, 2), (1, 2)][r % 3];
        cube.apply(&Move { face: Face::ALL[r / 3 % 6], layers, turns: (r / 18 % 3) as u8 + 1 });
    }
    cube
}

fn main() {
    let started = Instant::now();
    let tables = Tables::new();
    println!("4x4 tables (centres + 3x3): {:.0} ms", started.elapsed().as_secs_f64() * 1000.0);
    let (mut times, mut lengths) = (Vec::new(), Vec::new());
    for seed in 0..100 {
        let state = scramble(seed).to_string();
        let started = Instant::now();
        lengths.push(solve(&tables, &state).unwrap().moves.len());
        times.push(started.elapsed().as_secs_f64() * 1000.0);
    }
    println!(
        "100 solves: mean {:.0} ms, max {:.0} ms, mean {:.1} moves, longest {}",
        times.iter().sum::<f64>() / 100.0,
        times.iter().cloned().fold(0.0, f64::max),
        lengths.iter().sum::<usize>() as f64 / 100.0,
        lengths.iter().max().unwrap()
    );
}
