//! The 3x3 as 8 corners and 12 edges: where each piece is and how it is turned.
//!
//! Piece order and the move tables follow Herbert Kociemba's conventions:
//! corners URF UFL ULB UBR DFR DLF DBL DRB, edges UR UF UL UB DR DF DL DB FR FL BL BR.

use crate::notation::{Face, Move};

const U: u8 = 0;
const R: u8 = 1;
const F: u8 = 2;
const D: u8 = 3;
const L: u8 = 4;
const B: u8 = 5;

/// Sticker numbers of each corner slot, starting with its U or D sticker, going clockwise.
const CORNER_STICKERS: [[usize; 3]; 8] = [
    [8, 9, 20],
    [6, 18, 38],
    [0, 36, 47],
    [2, 45, 11],
    [29, 26, 15],
    [27, 44, 24],
    [33, 53, 42],
    [35, 17, 51],
];
const CORNER_COLORS: [[u8; 3]; 8] = [
    [U, R, F],
    [U, F, L],
    [U, L, B],
    [U, B, R],
    [D, F, R],
    [D, L, F],
    [D, B, L],
    [D, R, B],
];
const EDGE_STICKERS: [[usize; 2]; 12] = [
    [5, 10],
    [7, 19],
    [3, 37],
    [1, 46],
    [32, 16],
    [28, 25],
    [30, 43],
    [34, 52],
    [23, 12],
    [21, 41],
    [50, 39],
    [48, 14],
];
const EDGE_COLORS: [[u8; 2]; 12] = [
    [U, R],
    [U, F],
    [U, L],
    [U, B],
    [D, R],
    [D, F],
    [D, L],
    [D, B],
    [F, R],
    [F, L],
    [B, L],
    [B, R],
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CubieCube {
    /// cp[slot] = the corner sitting in that slot.
    pub cp: [u8; 8],
    /// co[slot] = how far that corner is twisted clockwise (0, 1 or 2).
    pub co: [u8; 8],
    pub ep: [u8; 12],
    /// eo[slot] = 1 if that edge is flipped.
    pub eo: [u8; 12],
}

/// Ways a set of stickers can fail to be a real cube, worst first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    Counts,
    Centres,
    FakeCorner,
    FakeEdge,
    TwistedCorner,
    FlippedEdge,
    Swapped,
}

impl Problem {
    pub fn message(self) -> &'static str {
        match self {
            Problem::Counts => "Every colour must appear exactly 9 times.",
            Problem::Centres => "The centre stickers are not in the expected places.",
            Problem::FakeCorner => "At least one corner has a colour combination that does not exist.",
            Problem::FakeEdge => "At least one edge has a colour combination that does not exist.",
            Problem::TwistedCorner => "One corner is twisted in place.",
            Problem::FlippedEdge => "One edge is flipped in place.",
            Problem::Swapped => "Two pieces are swapped.",
        }
    }
}

const fn identity<const N: usize>() -> [u8; N] {
    let mut out = [0; N];
    let mut i = 0;
    while i < N {
        out[i] = i as u8;
        i += 1;
    }
    out
}

/// One clockwise quarter turn of each face, in U R F D L B order.
pub const MOVE_CUBES: [CubieCube; 6] = [
    CubieCube { cp: [3, 0, 1, 2, 4, 5, 6, 7], co: [0; 8], ep: [3, 0, 1, 2, 4, 5, 6, 7, 8, 9, 10, 11], eo: [0; 12] },
    CubieCube {
        cp: [4, 1, 2, 0, 7, 5, 6, 3],
        co: [2, 0, 0, 1, 1, 0, 0, 2],
        ep: [8, 1, 2, 3, 11, 5, 6, 7, 4, 9, 10, 0],
        eo: [0; 12],
    },
    CubieCube {
        cp: [1, 5, 2, 3, 0, 4, 6, 7],
        co: [1, 2, 0, 0, 2, 1, 0, 0],
        ep: [0, 9, 2, 3, 4, 8, 6, 7, 1, 5, 10, 11],
        eo: [0, 1, 0, 0, 0, 1, 0, 0, 1, 1, 0, 0],
    },
    CubieCube { cp: [0, 1, 2, 3, 5, 6, 7, 4], co: [0; 8], ep: [0, 1, 2, 3, 5, 6, 7, 4, 8, 9, 10, 11], eo: [0; 12] },
    CubieCube {
        cp: [0, 2, 6, 3, 4, 1, 5, 7],
        co: [0, 1, 2, 0, 0, 2, 1, 0],
        ep: [0, 1, 10, 3, 4, 5, 9, 7, 8, 2, 6, 11],
        eo: [0; 12],
    },
    CubieCube {
        cp: [0, 1, 3, 7, 4, 5, 2, 6],
        co: [0, 0, 1, 2, 0, 0, 2, 1],
        ep: [0, 1, 2, 11, 4, 5, 6, 10, 8, 9, 3, 7],
        eo: [0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 1, 1],
    },
];

impl CubieCube {
    pub const SOLVED: CubieCube = CubieCube { cp: identity(), co: [0; 8], ep: identity(), eo: [0; 12] };

    /// This cube followed by `other`.
    pub fn multiply(&self, other: &CubieCube) -> CubieCube {
        let mut out = *self;
        for slot in 0..8 {
            let from = other.cp[slot] as usize;
            out.cp[slot] = self.cp[from];
            out.co[slot] = (self.co[from] + other.co[slot]) % 3;
        }
        for slot in 0..12 {
            let from = other.ep[slot] as usize;
            out.ep[slot] = self.ep[from];
            out.eo[slot] = (self.eo[from] + other.eo[slot]) % 2;
        }
        out
    }

    /// Apply an outer-layer move.
    pub fn apply(&mut self, m: &Move) {
        debug_assert_eq!(m.layers, (1, 1), "a 3x3 piece model only has outer moves");
        for _ in 0..m.turns {
            *self = self.multiply(&MOVE_CUBES[m.face.index()]);
        }
    }

    /// Read 54 face letters. Gives the first problem found if the cube cannot exist.
    pub fn from_facelets(text: &str) -> Result<CubieCube, Problem> {
        let stickers: Vec<u8> = text
            .chars()
            .map(|c| Face::from_letter(c).map_or(u8::MAX, |face| face.index() as u8))
            .collect();
        if stickers.len() != 54 || (0..6).any(|face| stickers.iter().filter(|&&s| s == face).count() != 9) {
            return Err(Problem::Counts);
        }
        if (0..6).any(|face| stickers[face * 9 + 4] != face as u8) {
            return Err(Problem::Centres);
        }

        let mut cube = CubieCube::SOLVED;
        (cube.cp, cube.co) = read_corners(|i| stickers[i])?;

        for (slot, slots) in EDGE_STICKERS.iter().enumerate() {
            let colors = slots.map(|i| stickers[i]);
            let (piece, flip) = EDGE_COLORS
                .iter()
                .enumerate()
                .find_map(|(piece, c)| match colors {
                    _ if colors == *c => Some((piece, 0)),
                    [a, b] if [b, a] == *c => Some((piece, 1)),
                    _ => None,
                })
                .ok_or(Problem::FakeEdge)?;
            cube.ep[slot] = piece as u8;
            cube.eo[slot] = flip;
        }
        if !is_permutation(&cube.ep) {
            return Err(Problem::FakeEdge);
        }

        check_twist(&cube.co)?;
        if cube.eo.iter().map(|&f| f as u32).sum::<u32>() % 2 != 0 {
            return Err(Problem::FlippedEdge);
        }
        if is_odd(&cube.cp) != is_odd(&cube.ep) {
            return Err(Problem::Swapped);
        }
        Ok(cube)
    }
}

/// Read the 8 corners. `color(i)` gives the colour of 3x3 sticker `i`, so a bigger
/// cube can pass the matching sticker of its own.
pub fn read_corners(color: impl Fn(usize) -> u8) -> Result<([u8; 8], [u8; 8]), Problem> {
    let (mut cp, mut co) = ([0; 8], [0; 8]);
    for (slot, slots) in CORNER_STICKERS.iter().enumerate() {
        let colors = slots.map(&color);
        let twist = colors.iter().position(|&c| c == U || c == D).ok_or(Problem::FakeCorner)?;
        let (next, after) = (colors[(twist + 1) % 3], colors[(twist + 2) % 3]);
        let piece = CORNER_COLORS
            .iter()
            .position(|c| c[1] == next && c[2] == after && c[0] == colors[twist])
            .ok_or(Problem::FakeCorner)?;
        cp[slot] = piece as u8;
        co[slot] = twist as u8;
    }
    if !is_permutation(&cp) {
        return Err(Problem::FakeCorner);
    }
    Ok((cp, co))
}

pub fn check_twist(co: &[u8; 8]) -> Result<(), Problem> {
    match co.iter().map(|&t| t as u32).sum::<u32>() % 3 {
        0 => Ok(()),
        _ => Err(Problem::TwistedCorner),
    }
}

fn is_permutation(pieces: &[u8]) -> bool {
    let mut seen = vec![false; pieces.len()];
    pieces.iter().all(|&p| !std::mem::replace(&mut seen[p as usize], true))
}

pub fn is_odd(pieces: &[u8]) -> bool {
    let mut swaps = 0;
    for i in 0..pieces.len() {
        for j in i + 1..pieces.len() {
            swaps += (pieces[i] > pieces[j]) as u32;
        }
    }
    swaps % 2 == 1
}
