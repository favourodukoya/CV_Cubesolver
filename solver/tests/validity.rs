mod common;

use common::fixtures;
use cubesolver::notation::parse_moves;
use cubesolver::three::cubie::CubieCube;
use cubesolver::three::find_problem;

#[test]
fn agrees_with_desktop() {
    for entry in fixtures("problems3.json") {
        let state = entry["state"].as_str().unwrap();
        let expected = entry["problem"].as_str().map(str::to_string);
        assert_eq!(find_problem(state), expected, "{state}");
    }
}

#[test]
fn question_marks_are_reported() {
    let state = "?".repeat(4) + "U" + &"?".repeat(49);
    assert_eq!(find_problem(&state).unwrap(), "Every colour must appear exactly 9 times.");
}

#[test]
fn cubie_moves_match_facelet_moves() {
    for entry in fixtures("scrambles3.json") {
        let mut cube = CubieCube::SOLVED;
        for m in parse_moves(entry["scramble"].as_str().unwrap(), 3).unwrap() {
            cube.apply(&m);
        }
        assert_eq!(CubieCube::from_facelets(entry["state"].as_str().unwrap()), Ok(cube));
    }
}
