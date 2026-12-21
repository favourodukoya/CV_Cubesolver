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
}

impl Default for Scene {
    fn default() -> Self {
        Scene { angle: 0.0, light: [1.0; 3], size: 300.0, seed: 1 }
    }
}

/// Draw stickers given as face letters (U R F D L B, coloured white red green yellow orange blue).
pub fn draw_face(stickers: &str, n: usize, scene: &Scene) -> Picture {
    let (width, height) = (640, 480);
    let mut rgb = vec![[0f32; 3]; width * height];
    for (i, pixel) in rgb.iter_mut().enumerate() {
        *pixel = if i / width >= 360 { [112.0, 98.0, 88.0] } else { [132.0, 142.0, 150.0] };
    }
    let (cos, sin) = (scene.angle.to_radians().cos(), scene.angle.to_radians().sin());
    let pitch = scene.size / n as f32;
    let mut square = |x: f32, y: f32, half: f32, colour: [u8; 3]| {
        let reach = half * 1.5;
        let (cx, cy) = (320.0 + x * cos - y * sin, 240.0 + x * sin + y * cos);
        for py in (cy - reach).max(0.0) as usize..((cy + reach) as usize).min(height) {
            for px in (cx - reach).max(0.0) as usize..((cx + reach) as usize).min(width) {
                let (dx, dy) = (px as f32 - cx, py as f32 - cy);
                let (lx, ly) = (dx * cos + dy * sin, -dx * sin + dy * cos);
                if lx.abs() <= half && ly.abs() <= half {
                    rgb[py * width + px] = colour.map(f32::from);
                }
            }
        }
    };
    square(0.0, 0.0, scene.size / 2.0 + 6.0, [22, 22, 22]);
    for (i, letter) in stickers.chars().enumerate() {
        let face = "URFDLB".find(letter).unwrap();
        let x = ((i % n) as f32 - (n as f32 - 1.0) / 2.0) * pitch;
        let y = ((i / n) as f32 - (n as f32 - 1.0) / 2.0) * pitch;
        square(x, y, pitch * 0.43, PALETTE[face].1);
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
