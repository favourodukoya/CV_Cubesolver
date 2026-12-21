//! Where the 4x4's pieces are among its 96 stickers.
//!
//! A 4x4 has 8 corners (like a 3x3), 24 centre stickers (4 per side, which move
//! between sides), and 24 edge pieces called wings, two along each edge.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::cube::{Cube, layout, move_permutation};
use crate::notation::{Face, Move};

pub const N: usize = 4;

/// Sticker number of a 4x4 sticker given its face, row and column.
pub fn sticker(face: usize, row: usize, col: usize) -> usize {
    face * N * N + row * N + col
}

/// The 24 centre stickers, side by side in face order.
pub fn centres() -> &'static [usize] {
    static CENTRES: OnceLock<Vec<usize>> = OnceLock::new();
    CENTRES.get_or_init(|| {
        (0..6).flat_map(|face| [(1, 1), (1, 2), (2, 1), (2, 2)].map(|(r, c)| sticker(face, r, c))).collect()
    })
}

/// The two stickers of each of the 24 wings.
pub fn wings() -> &'static [[usize; 2]] {
    static WINGS: OnceLock<Vec<[usize; 2]>> = OnceLock::new();
    WINGS.get_or_init(|| {
        let mut by_piece: HashMap<[i32; 3], Vec<usize>> = HashMap::new();
        for (i, (position, normal)) in layout(N).into_iter().enumerate() {
            let piece = [0, 1, 2].map(|k| position[k] - normal[k]);
            by_piece.entry(piece).or_default().push(i);
        }
        let mut wings: Vec<[usize; 2]> =
            by_piece.into_values().filter(|s| s.len() == 2).map(|s| [s[0].min(s[1]), s[0].max(s[1])]).collect();
        wings.sort();
        wings
    })
}

/// Every single quarter turn, outer and inner, as sticker maps.
pub fn quarter_turns() -> Vec<Vec<usize>> {
    Face::ALL
        .into_iter()
        .flat_map(|face| [(1, 1), (2, 2)].map(|layers| move_permutation(N, &Move { face, layers, turns: 1 })))
        .collect()
}

/// A 3x3 made from the corners, one wing per edge and one centre per side.
/// Once the centres are solved and the edges paired, this is the cube to finish.
pub fn to_3x3(cube: &Cube) -> String {
    let near = [0, 1, 3];
    let three: Cube = Cube {
        n: 3,
        stickers: (0..54).map(|i| cube.stickers[sticker(i / 9, near[i % 9 / 3], near[i % 3])]).collect(),
    };
    three.to_string()
}
