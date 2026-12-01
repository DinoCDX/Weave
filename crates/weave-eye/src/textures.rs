use std::fmt;
use std::path::Path;

use glam::Vec3;

#[derive(Clone, Debug, PartialEq)]
pub struct NormalMap {
    pub width: u32,
    pub height: u32,
    pub levels: Vec<Vec<u8>>,
}

#[derive(Debug)]
pub enum TextureError {
    Io(std::io::Error),
    Decode(String),
    Size { width: u32, height: u32 },
}

impl fmt::Display for TextureError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "could not read the texture: {error}"),
            Self::Decode(reason) => write!(f, "could not decode the texture: {reason}"),
            Self::Size { width, height } => {
                write!(
                    f,
                    "a normal map must be a non-empty power of two, got {width}x{height}"
                )
            }
        }
    }
}

impl std::error::Error for TextureError {}

impl NormalMap {
    pub fn from_rgba(width: u32, height: u32, rgba: &[u8]) -> Result<Self, TextureError> {
        if width == 0 || height == 0 || !width.is_power_of_two() || !height.is_power_of_two() {
            return Err(TextureError::Size { width, height });
        }
        if rgba.len() != (width * height * 4) as usize {
            return Err(TextureError::Decode(format!(
                "expected {} bytes for {width}x{height} RGBA, got {}",
                width * height * 4,
                rgba.len()
            )));
        }
        let mut levels = vec![rgba.to_vec()];
        let (mut w, mut h) = (width, height);
        while w > 1 || h > 1 {
            let Some(previous) = levels.last() else {
                break;
            };
            let next = halve(previous, w, h);
            levels.push(next);
            w = (w / 2).max(1);
            h = (h / 2).max(1);
        }
        Ok(Self {
            width,
            height,
            levels,
        })
    }

    pub fn load_png(path: &Path) -> Result<Self, TextureError> {
        let bytes = std::fs::read(path).map_err(TextureError::Io)?;
        let decoded = image::load_from_memory_with_format(&bytes, image::ImageFormat::Png)
            .map_err(|error| TextureError::Decode(error.to_string()))?
            .to_rgba8();
        Self::from_rgba(decoded.width(), decoded.height(), decoded.as_raw())
    }

    pub fn resampled(&self, width: u32, height: u32) -> Result<Self, TextureError> {
        if width == self.width && height == self.height {
            return Ok(self.clone());
        }
        let base = self.base();
        let mut out = Vec::with_capacity((width * height * 4) as usize);
        for y in 0..height {
            let sy = (y as u64 * self.height as u64 / height as u64) as u32;
            for x in 0..width {
                let sx = (x as u64 * self.width as u64 / width as u64) as u32;
                let i = ((sy * self.width + sx) * 4) as usize;
                out.extend_from_slice(&base[i..i + 4]);
            }
        }
        Self::from_rgba(width, height, &out)
    }

    pub fn base(&self) -> &[u8] {
        &self.levels[0]
    }
}

fn halve(source: &[u8], width: u32, height: u32) -> Vec<u8> {
    let next_w = (width / 2).max(1);
    let next_h = (height / 2).max(1);
    let mut out = Vec::with_capacity((next_w * next_h * 4) as usize);
    for y in 0..next_h {
        for x in 0..next_w {
            let mut sum = Vec3::ZERO;
            let mut alpha = 0u32;
            let mut count = 0u32;
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let sx = (x * 2 + dx).min(width - 1);
                let sy = (y * 2 + dy).min(height - 1);
                let i = ((sy * width + sx) * 4) as usize;
                let normal = Vec3::new(
                    source[i] as f32 / 255.0 * 2.0 - 1.0,
                    source[i + 1] as f32 / 255.0 * 2.0 - 1.0,
                    source[i + 2] as f32 / 255.0 * 2.0 - 1.0,
                );
                sum += normal;
                alpha += source[i + 3] as u32;
                count += 1;
            }
            let average = (sum / count as f32).normalize_or_zero();
            let average = if average == Vec3::ZERO {
                Vec3::Z
            } else {
                average
            };
            out.push(encode(average.x));
            out.push(encode(average.y));
            out.push(encode(average.z));
            out.push((alpha / count) as u8);
        }
    }
    out
}

fn encode(value: f32) -> u8 {
    ((value * 0.5 + 0.5) * 255.0).round().clamp(0.0, 255.0) as u8
}

fn bump_height(size: u32, cells: u32, x: i64, y: i64) -> f32 {
    let scale = cells as f32 / size as f32;
    let fx = (x.rem_euclid(size as i64) as f32) * scale;
    let fy = (y.rem_euclid(size as i64) as f32) * scale;
    let cx = fx.floor();
    let cy = fy.floor();
    let mut best: f32 = 0.0;
    for oy in -1..=1 {
        for ox in -1..=1 {
            let ux = cx + ox as f32;
            let uy = cy + oy as f32;
            let gx = ux.rem_euclid(cells as f32);
            let gy = uy.rem_euclid(cells as f32);
            let jitter = ((gx * 12.9898 + gy * 78.233).sin() * 43_758.547)
                .fract()
                .abs();
            let center_x = ux + 0.5 + (jitter - 0.5) * 0.3;
            let center_y = uy + 0.5 + (jitter * 3.0).fract() * 0.3 - 0.15;
            let dx = fx - center_x;
            let dy = fy - center_y;
            let distance = (dx * dx + dy * dy).sqrt() / 0.42;
            best = best.max((1.0 - distance * distance).max(0.0).sqrt());
        }
    }
    best
}

pub fn bumps_normal_rgba(size: u32, cells: u32, strength: f32) -> Vec<u8> {
    let size = size.max(4);
    let cells = cells.max(1);
    let mut out = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let (xi, yi) = (x as i64, y as i64);
            let dh_dx =
                (bump_height(size, cells, xi + 1, yi) - bump_height(size, cells, xi - 1, yi)) * 0.5;
            let dh_dy =
                (bump_height(size, cells, xi, yi + 1) - bump_height(size, cells, xi, yi - 1)) * 0.5;
            let normal = Vec3::new(-dh_dx * strength, -dh_dy * strength, 1.0).normalize();
            out.push(encode(normal.x));
            out.push(encode(normal.y));
            out.push(encode(normal.z));
            out.push(255);
        }
    }
    out
}

pub fn write_png(path: &Path, width: u32, height: u32, rgba: &[u8]) -> Result<(), TextureError> {
    let image = image::RgbaImage::from_raw(width, height, rgba.to_vec())
        .ok_or_else(|| TextureError::Decode("pixel buffer does not match the size".to_owned()))?;
    image
        .save_with_format(path, image::ImageFormat::Png)
        .map_err(|error| TextureError::Decode(error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unit_length_and_upward(rgba: &[u8]) -> bool {
        rgba.as_chunks::<4>().0.iter().all(|p| {
            let n = Vec3::new(
                p[0] as f32 / 255.0 * 2.0 - 1.0,
                p[1] as f32 / 255.0 * 2.0 - 1.0,
                p[2] as f32 / 255.0 * 2.0 - 1.0,
            );
            (n.length() - 1.0).abs() < 0.02 && n.z > 0.0
        })
    }

    #[test]
    fn the_procedural_bumps_are_unit_normals_facing_out_of_the_surface() {
        let rgba = bumps_normal_rgba(64, 4, 2.0);
        assert_eq!(rgba.len(), 64 * 64 * 4);
        assert!(unit_length_and_upward(&rgba));
    }

    #[test]
    fn the_height_field_repeats_exactly_every_tile() {
        let size = 32;
        for y in -3i64..35 {
            for x in -3i64..35 {
                let here = bump_height(size, 4, x, y);
                let shifted_x = bump_height(size, 4, x + size as i64, y);
                let shifted_y = bump_height(size, 4, x, y + size as i64);
                assert!((here - shifted_x).abs() < 1e-5, "x wrap at ({x},{y})");
                assert!((here - shifted_y).abs() < 1e-5, "y wrap at ({x},{y})");
            }
        }
    }

    #[test]
    fn mip_levels_are_built_down_to_one_texel_and_stay_unit_normals() {
        let base = bumps_normal_rgba(16, 2, 1.5);
        let map = NormalMap::from_rgba(16, 16, &base).expect("valid size");
        assert_eq!(map.levels.len(), 5);
        assert_eq!(map.levels.last().map(Vec::len), Some(4));
        for level in &map.levels {
            assert!(unit_length_and_upward(level) || level.len() == 4);
        }
    }

    #[test]
    fn resampling_changes_the_size_and_keeps_unit_normals() {
        let rgba = bumps_normal_rgba(64, 4, 2.0);
        let map = NormalMap::from_rgba(64, 64, &rgba).expect("valid");
        let small = map.resampled(16, 16).expect("valid size");
        assert_eq!((small.width, small.height), (16, 16));
        assert!(unit_length_and_upward(small.base()));
    }

    #[test]
    fn a_non_power_of_two_size_is_rejected() {
        let error = NormalMap::from_rgba(6, 8, &[0; 6 * 8 * 4]).unwrap_err();
        assert!(matches!(
            error,
            TextureError::Size {
                width: 6,
                height: 8
            }
        ));
    }

    #[test]
    fn a_normal_map_survives_a_png_round_trip() {
        let rgba = bumps_normal_rgba(32, 3, 2.0);
        let path = std::env::temp_dir().join(format!("weave-normal-{}.png", std::process::id()));
        write_png(&path, 32, 32, &rgba).expect("write");
        let loaded = NormalMap::load_png(&path).expect("read back");
        let _ = std::fs::remove_file(&path);
        assert_eq!((loaded.width, loaded.height), (32, 32));
        assert_eq!(loaded.base(), rgba.as_slice());
    }
}
