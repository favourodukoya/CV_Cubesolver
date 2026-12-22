//! Fake camera pictures of one side of a cube, so the scanner can be tested without a webcam.
//! The same scene as the desktop app's tests: a wall, a table, a black cube with stickers.

pub const PALETTE: [(&str, [u8; 3]); 6] = [
    ("white", [242, 242, 238]),
    ("red", [200, 35, 45]),
    ("green", [30, 155, 85]),
    ("yellow", [250, 210, 40]),
    ("orange", [250, 125, 30]),
    ("blue", [35, 90, 200]),
];

pub struct Picture {
    pub rgba: Vec<u8>,
    pub width: usize,
    pub height: usize,
}

pub struct Scene {
    pub angle: f32,
    pub light: [f32; 3],
    pub size: f32,
    pub seed: u64,
    /// Where the middle of the side is in the picture.
    pub at: [f32; 2],
    /// Width as a share of what it would be head-on: below 1, the cube is turned away.
    pub squash: f32,
    /// Coloured plastic with thin grey seams, instead of stickers on black.
    pub stickerless: bool,
    /// Coloured and dark things lying around behind the cube.
    pub clutter: bool,
}

impl Default for Scene {
    fn default() -> Self {
        Scene {
            angle: 0.0,
            light: [1.0; 3],
            size: 300.0,
            seed: 1,
            at: [320.0, 240.0],
            squash: 1.0,
            stickerless: false,
            clutter: false,
        }
    }
}

/// Draw stickers given as face letters (U R F D L B, coloured white red green yellow orange blue).
pub fn draw_face(stickers: &str, n: usize, scene: &Scene) -> Picture {
    let (width, height) = (640, 480);
    let mut rgb = vec![[0f32; 3]; width * height];
    for (i, pixel) in rgb.iter_mut().enumerate() {
        *pixel = if i / width >= 360 { [112.0, 98.0, 88.0] } else { [132.0, 142.0, 150.0] };
    }
    if scene.clutter {
        let mut rng = super::Rng::new(scene.seed + 77);
        for _ in 0..25 {
            let (left, top) = (rng.below(width), rng.below(height));
            let (w, h) = (20 + rng.below(140), 20 + rng.below(140));
            let colour = [0; 3].map(|_| 10.0 + rng.below(235) as f32);
            for y in top..(top + h).min(height) {
                rgb[y * width + left..y * width + (left + w).min(width)].fill(colour);
            }
        }
    }
    let (cos, sin) = (scene.angle.to_radians().cos(), scene.angle.to_radians().sin());
    let pitch = scene.size / n as f32;
    let mut square = |x: f32, y: f32, half: f32, colour: [u8; 3]| {
        let reach = half * 1.5;
        let (cx, cy) = (scene.at[0] + (x * cos - y * sin) * scene.squash, scene.at[1] + x * sin + y * cos);
        for py in (cy - reach).max(0.0) as usize..((cy + reach) as usize).min(height) {
            for px in (cx - reach).max(0.0) as usize..((cx + reach) as usize).min(width) {
                let (dx, dy) = ((px as f32 - cx) / scene.squash, py as f32 - cy);
                let (lx, ly) = (dx * cos + dy * sin, -dx * sin + dy * cos);
                if lx.abs() <= half && ly.abs() <= half {
                    rgb[py * width + px] = colour.map(f32::from);
                }
            }
        }
    };
    let (plastic, sticker) = if scene.stickerless { ([60; 3], 0.475) } else { ([22; 3], 0.43) };
    square(0.0, 0.0, scene.size / 2.0 + if scene.stickerless { 0.0 } else { 6.0 }, plastic);
    for (i, letter) in stickers.chars().enumerate() {
        let face = "URFDLB".find(letter).unwrap();
        let x = ((i % n) as f32 - (n as f32 - 1.0) / 2.0) * pitch;
        let y = ((i / n) as f32 - (n as f32 - 1.0) / 2.0) * pitch;
        square(x, y, pitch * sticker, PALETTE[face].1);
    }

    let mut noise = scene.seed.wrapping_mul(6364136223846793005).wrapping_add(1);
    let mut rgba = Vec::with_capacity(width * height * 4);
    for (i, pixel) in rgb.iter().enumerate() {
        let shade = 1.05 - 0.2 * (i % width) as f32 / width as f32;
        for (c, value) in pixel.iter().enumerate() {
            noise = noise.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let jitter = ((noise >> 40) % 15) as f32 - 7.0;
            rgba.push((value * shade * scene.light[c] + jitter).clamp(0.0, 255.0) as u8);
        }
        rgba.push(255);
    }
    Picture { rgba, width, height }
}
