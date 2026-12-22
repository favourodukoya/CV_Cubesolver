mod common;

use common::Rng;
use cubesolver::cube::Cube;
use cubesolver::notation::{format_moves, parse_moves};
use cubesolver::tidy::tidy;

fn tidied(moves: &str, n: usize) -> String {
    format_moves(&tidy(&parse_moves(moves, n).unwrap()))
}

#[test]
fn turns_of_the_same_layer_add_up() {
    assert_eq!(tidied("R R", 3), "R2");
    assert_eq!(tidied("R R2", 3), "R'");
    assert_eq!(tidied("U R R' U'", 3), "");
    assert_eq!(tidied("u2 u2", 4), "");
}

#[test]
fn turns_on_the_same_axis_meet_across_each_other() {
    // L and r don't change what R does, so the two R turns can meet.
    assert_eq!(tidied("R L r R", 4), "R2 r L");
    assert_eq!(tidied("u d' U u'", 4), "U d'");
    // F is on another axis, so the R turns stay apart.
    assert_eq!(tidied("R F R", 3), "R F R");
}

#[test]
fn an_outer_and_inner_turn_together_become_one_wide_turn() {
    assert_eq!(tidied("R r", 4), "Rw");
    assert_eq!(tidied("r' F R'", 4), "r' F R'");
    assert_eq!(tidied("u2 U2", 4), "Uw2");
}

#[test]
fn a_tidied_solution_does_exactly_the_same() {
    let mut rng = Rng::new(5);
    let all = common::all_moves(4);
    for _ in 0..200 {
        // Few distinct moves, so plenty of them cancel.
        let moves: Vec<_> = (0..30).map(|_| all[rng.below(all.len())]).filter(|m| m.layers.1 <= 2).collect();
        let mut long = Cube::solved(4);
        long.apply_all(&moves);
        let tidy = tidy(&moves);
        let mut short = Cube::solved(4);
        short.apply_all(&tidy);
        assert_eq!(long, short, "{} became {}", format_moves(&moves), format_moves(&tidy));
        assert!(tidy.len() <= moves.len());
    }
}

/// Not a check, a measurement: `cargo test --release --test tidy -- --ignored --nocapture`.
#[test]
#[ignore]
fn how_much_tidying_saves_on_a_4x4() {
    let tables = cubesolver::four::Tables::new();
    let (mut before, mut after) = (0, 0);
    for seed in 0..100 {
        let moves = cubesolver::four::solve(&tables, &common::scrambled(4, 1000 + seed).to_string()).unwrap().moves;
        before += moves.len();
        after += tidy(&moves).len();
    }
    println!("100 solves: {:.1} moves on average, {:.1} after tidying", before as f64 / 100.0, after as f64 / 100.0);
}
