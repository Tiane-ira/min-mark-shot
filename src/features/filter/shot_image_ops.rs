//! 【滤镜】【像素算子】纯 Rust 预乘 ARGB 像素缓存、盒式高斯模糊、像素化与直通色滤镜

use std::sync::Arc;

pub const MAX_PIXELS: usize = 128 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageError {
    Dimensions,
    Stride,
    BufferTooSmall,
    Allocation,
    Parameter,
}

#[derive(Clone, Copy)]
pub struct ImageView<'a> {
    pixels: &'a [u32],
    width: i32,
    height: i32,
    stride: usize,
}

impl<'a> ImageView<'a> {
    pub fn new(
        pixels: &'a [u32],
        width: i32,
        height: i32,
        stride: usize,
    ) -> Result<Self, ImageError> {
        pixel_count(width, height)?;
        if stride < width as usize {
            return Err(ImageError::Stride);
        }
        let needed = stride
            .checked_mul((height - 1) as usize)
            .and_then(|n| n.checked_add(width as usize))
            .ok_or(ImageError::Stride)?;
        if needed > pixels.len() {
            return Err(ImageError::BufferTooSmall);
        }
        Ok(Self {
            pixels,
            width,
            height,
            stride,
        })
    }

    pub fn width(self) -> i32 {
        self.width
    }

    pub fn height(self) -> i32 {
        self.height
    }

    pub fn row(self, y: i32) -> &'a [u32] {
        let start = y as usize * self.stride;
        &self.pixels[start..start + self.width as usize]
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Image {
    width: i32,
    height: i32,
    pixels: Arc<Vec<u32>>,
}

impl Image {
    pub fn from_pixels(width: i32, height: i32, pixels: Vec<u32>) -> Result<Self, ImageError> {
        if pixel_count(width, height)? != pixels.len() {
            return Err(ImageError::BufferTooSmall);
        }
        Ok(Self {
            width,
            height,
            pixels: Arc::new(pixels),
        })
    }

    pub fn width(&self) -> i32 {
        self.width
    }

    pub fn height(&self) -> i32 {
        self.height
    }

    pub fn pixels(&self) -> &[u32] {
        &self.pixels
    }

    pub fn row(&self, y: i32) -> &[u32] {
        let start = y as usize * self.width as usize;
        &self.pixels[start..start + self.width as usize]
    }
}

pub fn pixel_count(width: i32, height: i32) -> Result<usize, ImageError> {
    if width <= 0 || height <= 0 {
        return Err(ImageError::Dimensions);
    }
    let count = (width as usize)
        .checked_mul(height as usize)
        .ok_or(ImageError::Dimensions)?;
    if count > MAX_PIXELS {
        return Err(ImageError::Dimensions);
    }
    Ok(count)
}

pub fn allocate(count: usize) -> Result<Vec<u32>, ImageError> {
    if count > MAX_PIXELS {
        return Err(ImageError::Dimensions);
    }
    let mut pixels = Vec::new();
    pixels
        .try_reserve_exact(count)
        .map_err(|_| ImageError::Allocation)?;
    pixels.resize(count, 0);
    Ok(pixels)
}

pub mod blur {
    use super::{Image, ImageError, ImageView, allocate, pixel_count};

    pub fn radii(sigma: f64) -> [i32; 3] {
        let sigma = if sigma.is_finite() {
            sigma.clamp(1.0, 2048.0)
        } else {
            1.0
        };
        let mut lower = (4.0 * sigma * sigma + 1.0).sqrt().floor() as i32;
        if lower % 2 == 0 {
            lower -= 1;
        }
        lower = lower.max(1);
        let count = ((12.0 * sigma * sigma
            - 3.0 * f64::from(lower).powi(2)
            - 12.0 * f64::from(lower)
            - 9.0)
            / (-4.0 * f64::from(lower) - 4.0))
            .round() as i32;
        std::array::from_fn(|index| {
            ((if (index as i32) < count {
                lower
            } else {
                lower + 2
            }) - 1)
                / 2
        })
    }

    fn box_pass(
        source: &[u32],
        target: &mut [u32],
        size: (i32, i32),
        radius: i32,
        horizontal: bool,
    ) {
        let (width, height) = size;
        let (lines, length) = if horizontal {
            (height, width)
        } else {
            (width, height)
        };
        let window = i64::from(radius * 2 + 1);
        let index = |line: i32, position: i32| {
            if horizontal {
                line as usize * width as usize + position as usize
            } else {
                position as usize * width as usize + line as usize
            }
        };
        for line in 0..lines {
            let mut sum = [0_i64; 4];
            for offset in -radius..=radius {
                let pixel = source[index(line, offset.clamp(0, length - 1))];
                for (channel, total) in sum.iter_mut().enumerate() {
                    *total += i64::from((pixel >> (channel * 8)) & 255);
                }
            }
            for position in 0..length {
                target[index(line, position)] =
                    sum.iter().enumerate().fold(0, |pixel, (channel, total)| {
                        pixel | ((*total / window) as u32) << (channel * 8)
                    });
                let incoming = source[index(line, (position + radius + 1).min(length - 1))];
                let outgoing = source[index(line, (position - radius).max(0))];
                for (channel, total) in sum.iter_mut().enumerate() {
                    *total += i64::from((incoming >> (channel * 8)) & 255)
                        - i64::from((outgoing >> (channel * 8)) & 255);
                }
            }
        }
    }

    pub fn gaussian_owned(
        mut pixels: Vec<u32>,
        width: i32,
        height: i32,
        radius: i32,
    ) -> Result<Image, ImageError> {
        if pixel_count(width, height)? != pixels.len() || radius > 4096 {
            return Err(ImageError::Parameter);
        }
        if radius < 1 || width < 2 || height < 2 {
            return Image::from_pixels(width, height, pixels);
        }
        let mut scratch = allocate(pixels.len())?;
        for radius in radii((f64::from(radius) / 2.0).max(1.0)) {
            if radius > 0 {
                box_pass(&pixels, &mut scratch, (width, height), radius, true);
                box_pass(&scratch, &mut pixels, (width, height), radius, false);
            }
        }
        Image::from_pixels(width, height, pixels)
    }

    pub fn gaussian(source: ImageView<'_>, radius: i32) -> Result<Image, ImageError> {
        let mut pixels = allocate(pixel_count(source.width(), source.height())?)?;
        let width = source.width() as usize;
        for y in 0..source.height() {
            pixels[y as usize * width..(y as usize + 1) * width].copy_from_slice(source.row(y));
        }
        gaussian_owned(pixels, source.width(), source.height(), radius)
    }
}

pub mod filters {
    #[derive(Clone, Copy, Debug)]
    pub enum Filter {
        Grayscale,
        Invert,
        Brighten(f64),
    }

    fn premultiply(value: u32, alpha: u32) -> u32 {
        let product = value * alpha + 128;
        (product + (product >> 8)) >> 8
    }

    pub fn transform(pixel: u32, filter: Filter) -> u32 {
        let alpha = pixel >> 24;
        let rgb = [(pixel >> 16) & 255, (pixel >> 8) & 255, pixel & 255];
        let mapped = match filter {
            Filter::Grayscale => {
                let gray = (rgb[0] * 11 + rgb[1] * 16 + rgb[2] * 5) / 32;
                [gray; 3]
            }
            Filter::Invert => rgb.map(|channel| 255 - channel),
            Filter::Brighten(amount) => {
                let amount = if amount.is_finite() {
                    amount.clamp(0.0, 1.0)
                } else {
                    0.0
                };
                rgb.map(|channel| {
                    (f64::from(channel) + f64::from(255 - channel) * amount).round() as u32
                })
            }
        }
        .map(|channel| premultiply(channel, alpha));
        (alpha << 24) | (mapped[0] << 16) | (mapped[1] << 8) | mapped[2]
    }

    pub fn blur_radius(strength: f64) -> i32 {
        if strength.is_finite() {
            strength.round().clamp(1.0, 48.0) as i32
        } else {
            1
        }
    }

    pub fn brightness_amount(strength: f64) -> f64 {
        if strength.is_finite() {
            (strength / 60.0).clamp(0.05, 0.9)
        } else {
            0.05
        }
    }

    pub fn apply(source: super::ImageView<'_>, filter: Filter) -> Result<super::Image, super::ImageError> {
        let mut pixels = super::allocate(super::pixel_count(source.width(), source.height())?)?;
        let width = source.width() as usize;
        for y in 0..source.height() {
            let row = &mut pixels[y as usize * width..(y as usize + 1) * width];
            for (dst, &src) in row.iter_mut().zip(source.row(y)) {
                *dst = transform(src, filter);
            }
        }
        super::Image::from_pixels(source.width(), source.height(), pixels)
    }
}

pub mod pixelate {
    use super::{Image, ImageError, ImageView, allocate, pixel_count};

    pub fn apply(source: ImageView<'_>, block_size: i32) -> Result<Image, ImageError> {
        let block_size = block_size.clamp(2, 96);
        let width = source.width();
        let height = source.height();
        let mut output = allocate(pixel_count(width, height)?)?;
        for top in (0..height).step_by(block_size as usize) {
            let bottom = (top + block_size).min(height);
            for left in (0..width).step_by(block_size as usize) {
                let right = (left + block_size).min(width);
                let mut sums = [0_u64; 4];
                for y in top..bottom {
                    for &pixel in &source.row(y)[left as usize..right as usize] {
                        for (channel, sum) in sums.iter_mut().enumerate() {
                            *sum += u64::from((pixel >> (channel * 8)) & 255);
                        }
                    }
                }
                let count = (right - left) as u64 * (bottom - top) as u64;
                let average = sums.iter().enumerate().fold(0, |pixel, (channel, sum)| {
                    pixel | (((sum + count / 2) / count) as u32) << (channel * 8)
                });
                for y in top..bottom {
                    output[y as usize * width as usize + left as usize
                        ..y as usize * width as usize + right as usize]
                        .fill(average);
                }
            }
        }
        Image::from_pixels(width, height, output)
    }
}
