//! Faces and moves, and the standard way of writing them down.
//!
//! `R` turns the outer right layer clockwise (as seen looking at the right side),
//! `R'` turns it back and `R2` turns it halfway. `Rw` turns the outer two layers
//! together and `r` turns only the second layer.

use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Face {
    U,
    R,
    F,
    D,
    L,
    B,
}

impl Face {
    /// The order faces appear in a sticker string.
    pub const ALL: [Face; 6] = [Face::U, Face::R, Face::F, Face::D, Face::L, Face::B];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn letter(self) -> char {
        b"URFDLB"[self.index()] as char
    }

    pub fn from_letter(letter: char) -> Option<Face> {
        Face::ALL.into_iter().find(|face| face.letter() == letter)
    }

    /// The direction this face points (x right, y up, z towards you).
    pub fn normal(self) -> [i32; 3] {
        match self {
            Face::U => [0, 1, 0],
            Face::R => [1, 0, 0],
            Face::F => [0, 0, 1],
            Face::D => [0, -1, 0],
            Face::L => [-1, 0, 0],
            Face::B => [0, 0, -1],
        }
    }
}

/// Turning one block of layers. Layers count from the face inwards, starting at 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Move {
    pub face: Face,
    pub layers: (u8, u8),
    /// Clockwise quarter turns: 1, 2 or 3 (3 is written `'`).
    pub turns: u8,
}

impl Move {
    pub fn new(face: Face, turns: u8) -> Move {
        Move { face, layers: (1, 1), turns }
    }

    pub fn inverse(&self) -> Move {
        Move { turns: 4 - self.turns, ..*self }
    }
}

impl fmt::Display for Move {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let letter = self.face.letter();
        match self.layers {
            (1, 1) => write!(f, "{letter}")?,
            (1, 2) => write!(f, "{letter}w")?,
            (2, 2) => write!(f, "{}", letter.to_ascii_lowercase())?,
            (from, to) => write!(f, "{letter}[{from}-{to}]")?,
        }
        f.write_str(match self.turns {
            1 => "",
            2 => "2",
            _ => "'",
        })
    }
}

pub fn format_moves(moves: &[Move]) -> String {
    moves.iter().map(Move::to_string).collect::<Vec<_>>().join(" ")
}

/// Read moves such as "R U' Fw2 r" for a cube with `n` layers.
pub fn parse_moves(text: &str, n: usize) -> Result<Vec<Move>, String> {
    text.split_whitespace().map(|token| parse_move(token, n)).collect()
}

fn parse_move(token: &str, n: usize) -> Result<Move, String> {
    let unknown = || format!("Unknown move \"{token}\".");
    let mut chars = token.chars();
    let first = chars.next().ok_or_else(unknown)?;
    let face = Face::from_letter(first.to_ascii_uppercase()).ok_or_else(unknown)?;
    let mut rest = chars.as_str();

    let layers = if first.is_ascii_lowercase() {
        if n < 4 {
            return Err(format!("\"{token}\" turns an inner layer, which needs a 4x4 or bigger."));
        }
        (2, 2)
    } else if let Some(after) = rest.strip_prefix('w') {
        if n < 3 {
            return Err(format!("\"{token}\" is a wide move, which needs a 3x3 or bigger."));
        }
        rest = after;
        (1, 2)
    } else {
        (1, 1)
    };

    let turns = match rest {
        "" => 1,
        "2" | "2'" => 2,
        "'" => 3,
        _ => return Err(unknown()),
    };
    Ok(Move { face, layers, turns })
}
