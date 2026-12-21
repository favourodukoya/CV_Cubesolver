mod common;

use common::scrambled;
use cubesolver::cube::Cube;
use cubesolver::four::{find_problem, pieces};

fn swap(state: &str, i: usize, j: usize) -> String {
    let mut s: Vec<char> = state.chars().collect();
    s.swap(i, j);
    s.into_iter().collect()
}

#[test]
fn real_cubes_pass() {
    assert_eq!(find_problem(&Cube::solved(4).to_string()), None);
    for seed in 0..30 {
        let state = scrambled(4, seed).to_string();
        assert_eq!(find_problem(&state), None, "{state}");
    }
}

#[test]
fn flipped_edge_piece_is_reported() {
    let state = scrambled(4, 3).to_string();
    let [a, b] = pieces::wings()[0];
    let broken = swap(&state, a, b);
    if broken != state {
        assert_eq!(
            find_problem(&broken).unwrap(),
            "At least one edge piece has a colour combination that does not exist."
        );
    }
}

#[test]
fn twisted_corner_is_reported() {
    // The U-R-F corner: U row 3 col 3, R row 0 col 0, F row 0 col 3.
    let solved = Cube::solved(4).to_string();
    let mut s: Vec<char> = solved.chars().collect();
    let (u, r, f) = (15, 16, 35);
    (s[u], s[r], s[f]) = (s[r], s[f], s[u]);
    let twisted: String = s.into_iter().collect();
    assert_eq!(find_problem(&twisted).unwrap(), "One corner is twisted in place.");
}

#[test]
fn unfinished_colours_are_reported() {
    let state = "?".to_string() + &Cube::solved(4).to_string()[1..];
    assert_eq!(find_problem(&state).unwrap(), "Every colour must appear exactly 16 times.");
}

#[test]
fn has_24_centres_and_24_edge_pieces() {
    assert_eq!(pieces::centres().len(), 24);
    assert_eq!(pieces::wings().len(), 24);
}

#[test]
fn three_by_three_view_of_a_solved_cube_is_solved() {
    assert_eq!(pieces::to_3x3(&Cube::solved(4)), Cube::solved(3).to_string());
}
