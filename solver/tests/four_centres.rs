mod common;

use common::scrambled;
use cubesolver::four::centres::{CentreTables, solve_centres};
use cubesolver::four::pieces::centres;

#[test]
fn every_side_gets_its_own_centre_colour() {
    let tables = CentreTables::new();
    let mut total = 0;
    for seed in 0..30 {
        let mut cube = scrambled(4, 100 + seed);
        let moves = solve_centres(&tables, &cube);
        total += moves.len();
        cube.apply_all(&moves);
        for (k, &s) in centres().iter().enumerate() {
            assert_eq!(cube.stickers[s] as usize, k / 4, "seed {seed}: centre slot {k} is wrong");
        }
    }
    println!("average centre moves: {:.1}", total as f64 / 30.0);
}
