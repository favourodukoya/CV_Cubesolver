mod common;

use common::draw::{Scene, draw_face};
use common::{Rng, fixtures, scrambled};
use cubesolver::scan::assign::best_assignment;
use cubesolver::scan::colours::{classify, classify4};
use cubesolver::scan::find::read_face;

fn permutations(items: Vec<usize>) -> Vec<Vec<usize>> {
    if items.len() <= 1 {
        return vec![items];
    }
    let mut all = Vec::new();
    for i in 0..items.len() {
        let mut rest = items.clone();
        let first = rest.remove(i);
        for mut tail in permutations(rest) {
            tail.insert(0, first);
            all.push(tail);
        }
    }
    all
}

#[test]
fn assignment_matches_trying_everything() {
    let mut rng = Rng::new(5);
    let orders = permutations((0..6).collect());
    for _ in 0..50 {
        let cost: Vec<Vec<f64>> = (0..6).map(|_| (0..6).map(|_| rng.below(1000) as f64).collect()).collect();
        let total = |order: &[usize]| order.iter().enumerate().map(|(row, &col)| cost[row][col]).sum::<f64>();
        let cheapest = orders.iter().map(|o| total(o)).fold(f64::MAX, f64::min);
        assert_eq!(total(&best_assignment(&cost)), cheapest);
    }
}

const LIGHTS: [(&str, [f32; 3]); 4] = [
    ("neutral", [1.0, 1.0, 1.0]),
    ("warm lamp", [1.0, 0.85, 0.62]),
    ("cool daylight", [0.8, 0.92, 1.0]),
    ("dim", [0.45, 0.45, 0.45]),
];

#[test]
fn reads_whole_cubes_in_different_light() {
    for (name, light) in LIGHTS {
        for seed in 0..5 {
            // Ordinary scrambles: the centres stay put, as they do on any cube you hold.
            let state = fixtures("scrambles3.json")[150 + seed as usize]["state"].as_str().unwrap().to_string();
            let mut samples = Vec::new();
            for face in 0..6 {
                let angle = [-12.0, 0.0, 7.0, 15.0, -5.0, 3.0][face];
                let scene = Scene { angle, light, seed: seed * 10 + face as u64, ..Scene::default() };
                let picture = draw_face(&state[face * 9..face * 9 + 9], 3, &scene);
                let reading = read_face(&picture.rgba, picture.width, picture.height, 3);
                assert!(reading.detected, "{name}, seed {seed}: side {face} not found");
                samples.extend(reading.colours);
            }
            let result = classify(&samples.try_into().unwrap());
            assert_eq!(result.state, state, "{name}, seed {seed}");
            assert_eq!(result.names, ["white", "red", "green", "yellow", "orange", "blue"], "{name}");
        }
    }
}

#[test]
fn reads_whole_4x4s_in_different_light() {
    for (name, light) in LIGHTS {
        for seed in 0..5 {
            let state = scrambled(4, seed).to_string();
            let mut samples = Vec::new();
            for face in 0..6 {
                let angle = [-12.0, 0.0, 7.0, 15.0, -5.0, 3.0][face];
                let scene = Scene { angle, light, seed: seed * 10 + face as u64, ..Scene::default() };
                let picture = draw_face(&state[face * 16..face * 16 + 16], 4, &scene);
                let reading = read_face(&picture.rgba, picture.width, picture.height, 4);
                assert!(reading.detected, "{name}, seed {seed}: side {face} not found");
                samples.extend(reading.colours);
            }
            let (read, _) = classify4(&samples.try_into().unwrap());
            assert_eq!(read, state, "{name}, seed {seed}");
        }
    }
}
