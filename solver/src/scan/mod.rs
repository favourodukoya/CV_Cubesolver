//! Reading a cube from camera pictures: find the side in view, read its colours,
//! then (once every side is in) decide which colour each sticker is.

pub mod arrange;
pub mod assign;
pub mod colours;
pub mod find;

/// One side, as read from one picture.
#[derive(Clone, Debug)]
pub struct FaceReading {
    /// Picture position of each sticker, row by row.
    pub centres: Vec<[f32; 2]>,
    /// Pixels from one sticker to the next.
    pub pitch: f32,
    pub colours: Vec<[u8; 3]>,
    /// False when the cube wasn't found and the fixed guide grid was read instead.
    pub detected: bool,
}
