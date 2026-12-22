mod common;

use common::{fixtures, scrambled};
use cubesolver::scan::repair::{SIDEWAYS, WRONG_TURN, repair, rotate_side};

/// Well-mixed cubes only: after a few moves a side can look the same when rotated.
fn scramble(i: usize) -> String {
    let all = fixtures("scrambles3.json");
    let mixed = all.iter().filter(|e| e["scramble"].as_str().unwrap().split(' ').count() >= 20);
    mixed.map(|e| e["state"].as_str().unwrap().to_string()).nth(i).unwrap()
}

#[test]
fn a_possible_cube_comes_back_unchanged() {
    let state = scramble(0);
    let result = repair(3, &state).unwrap();
    assert_eq!(result.state, state);
    assert_eq!(result.fixed, None);
}

#[test]
fn one_sideways_side_is_fixed_or_needs_a_rescan_but_never_guessed() {
    let mut fixed = 0;
    for i in 0..12 {
        let state = scramble(i);
        let side = i % 6;
        let rotated = rotate_side(3, &state[side * 9..side * 9 + 9], 1 + i % 3);
        let scanned = format!("{}{}{}", &state[..side * 9], rotated, &state[side * 9 + 9..]);
        match repair(3, &scanned) {
            Ok(result) => {
                assert_eq!(result.state, state, "scramble {i}");
                assert_eq!(result.fixed, Some(SIDEWAYS));
                fixed += 1;
            }
            Err(message) => assert!(message.contains("more than one"), "{message}"),
        }
    }
    assert!(fixed >= 9, "only {fixed} of 12 fixed");
}

#[test]
fn turning_the_cube_the_wrong_way_is_fixed() {
    let state = scramble(3);
    let (u, r, f, d, l, b) = (&state[..9], &state[9..18], &state[18..27], &state[27..36], &state[36..45], &state[45..]);
    let scanned: String = [u, l, f, d, r, b].concat().chars().map(|c| match c { 'R' => 'L', 'L' => 'R', c => c }).collect();
    let result = repair(3, &scanned).unwrap();
    assert_eq!(result.state, state);
    assert_eq!(result.fixed, Some(WRONG_TURN));
    assert!(result.swapped_sides);
}

#[test]
fn an_impossible_cube_explains_itself() {
    let mut state: Vec<char> = scramble(0).chars().collect();
    state.swap(7, 19); // flip one edge
    let state: String = state.into_iter().collect();
    assert_eq!(repair(3, &state).unwrap_err(), "One edge is flipped in place.");
}

#[test]
fn sideways_sides_of_a_4x4_are_fixed() {
    for seed in 0..12 {
        let state = scrambled(4, seed).to_string();
        // Two sides turned, as happens when the top and bottom are tipped the wrong way.
        let turned: String = (0..6)
            .map(|side| rotate_side(4, &state[side * 16..side * 16 + 16], if side % 3 == 0 { 1 + seed as usize % 3 } else { 0 }))
            .collect();
        let result = repair(4, &turned).unwrap();
        assert_eq!(result.state, state, "seed {seed}");
        assert_eq!(result.fixed, Some(SIDEWAYS));
    }
}

#[test]
fn turning_a_4x4_the_wrong_way_is_fixed() {
    let state = scrambled(4, 3).to_string();
    let side = |i: usize| &state[i * 16..i * 16 + 16];
    let result = repair(4, &[side(0), side(4), side(2), side(3), side(1), side(5)].concat()).unwrap();
    assert_eq!(result.state, state);
    assert_eq!(result.fixed, Some(WRONG_TURN));
}
