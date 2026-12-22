mod common;

use common::scrambled;
use cubesolver::cube::Cube;
use cubesolver::four::centres::{CentreTables, solve_centres};
use cubesolver::four::edges::{macros, pair_edges, paired_count};
use cubesolver::four::pieces::centres;

fn centres_solved(cube: &Cube) -> bool {
    centres().iter().enumerate().all(|(k, &s)| cube.stickers[s] as usize == k / 4)
}

#[test]
fn every_macro_leaves_solved_centres_alone() {
    for (i, m) in macros().iter().enumerate() {
        let mut cube = Cube::solved(4);
        cube.apply_all(m);
        assert!(centres_solved(&cube), "macro {i} moves centres");
    }
}

#[test]
fn a_solved_cube_has_all_12_edges_paired() {
    assert_eq!(paired_count(&Cube::solved(4)), 12);
}

#[test]
fn pairs_the_edges_without_touching_the_centres() {
    let tables = CentreTables::new();
    let mut total = 0;
    for seed in 0..30 {
        let mut cube = scrambled(4, 200 + seed);
        cube.apply_all(&solve_centres(&tables, &cube));
        let moves = pair_edges(&cube).unwrap();
        total += moves.len();
        cube.apply_all(&moves);
        assert!(centres_solved(&cube), "seed {seed}: centres broken");
        assert!(paired_count(&cube) >= 11, "seed {seed}: only {} paired", paired_count(&cube));
    }
    let average = total as f64 / 30.0;
    println!("average pairing moves: {average:.1}");
    // The old fixed tricks took about 78. Short middles, chosen per step, take about 31.
    assert!(average < 35.0, "pairing took {average:.1} moves on average");
}
