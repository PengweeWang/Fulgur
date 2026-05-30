//! Image loading and decoding module.
//!
//! Supports PNG, JPEG, GIF (animated), WebP, BMP, TIFF, ICO, AVIF, and SVG.
//! All decoding runs on a background thread so the UI stays responsive.

use std::fmt;
use std::fs;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::sync::mpsc;

use anyhow::{Context, Result};
use egui::Color32;

// ---------------------------------------------------------------------------
// Public types
// ---------------------------------------------------------------------------

/// Info about a successfully loaded image.
#[derive(Clone)]
pub struct ImageInfo {
    pub file_name: String,
    pub file_size: u64,
    pub dimensions: (usize, usize),
    #[allow(dead_code)]
    pub path: PathBuf,
}

/// The decoded pixel data, either static or animated.
pub enum DecodedImage {
    Static(egui::ColorImage),
    Animated {
        frames: Vec<egui::ColorImage>,
        delays: Vec<f64>, // seconds per frame
    },
}

/// Everything that gets sent back from the loader thread.
pub struct LoadResult {
    pub decoded: DecodedImage,
    pub info: ImageInfo,
}

/// Events the UI thread can receive from the loader.
pub enum LoadEvent {
    /// The image was decoded successfully.
    Success(LoadResult),
    /// Something went wrong.
    Error(String),
}

// ---------------------------------------------------------------------------
// Public API
// ---------------------------------------------------------------------------

/// Spawn a background thread that decodes `path` and sends the result through
/// the returned receiver.
pub fn spawn_load(path: PathBuf) -> mpsc::Receiver<LoadEvent> {
    let (tx, rx) = mpsc::channel();

    std::thread::Builder::new()
        .name("img-loader".into())
        .spawn(move || {
            let result = load_image_from_path(&path);
            match result {
                Ok(decoded) => {
                    let file_size = fs::metadata(&path)
                        .map(|m| m.len())
                        .unwrap_or(0);
                    let dims = decoded.dimensions();
                    let info = ImageInfo {
                        file_name: path
                            .file_name()
                            .map(|s| s.to_string_lossy().to_string())
                            .unwrap_or_default(),
                        file_size,
                        dimensions: dims,
                        path,
                    };
                    let _ = tx.send(LoadEvent::Success(LoadResult { decoded, info }));
                }
                Err(e) => {
                    let _ = tx.send(LoadEvent::Error(format!("{:#}", e)));
                }
            }
        })
        .ok();

    rx
}

// ---------------------------------------------------------------------------
// Internal helpers
// ---------------------------------------------------------------------------

impl DecodedImage {
    fn dimensions(&self) -> (usize, usize) {
        match self {
            DecodedImage::Static(img) => (img.size[0], img.size[1]),
            DecodedImage::Animated { frames, .. } => {
                if let Some(first) = frames.first() {
                    (first.size[0], first.size[1])
                } else {
                    (0, 0)
                }
            }
        }
    }
}

/// Main decoding function.  Detects format by file extension.
fn load_image_from_path(path: &Path) -> Result<DecodedImage> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_lowercase())
        .unwrap_or_default();

    match ext.as_str() {
        "svg" | "svgz" => load_svg(path),
        "gif" => load_gif(path),
        _ => load_raster(path), // png, jpg, jpeg, webp, bmp, tiff, ico, avif, etc.
    }
}

/// Load a raster image via the `image` crate.
fn load_raster(path: &Path) -> Result<DecodedImage> {
    let img = image::ImageReader::open(path)
        .context("Cannot open file")?
        .with_guessed_format()
        .context("Cannot detect image format")?
        .decode()
        .context("Failed to decode image")?;

    let rgba = img.to_rgba8();
    let color_image = rgba_to_color_image(&rgba);
    Ok(DecodedImage::Static(color_image))
}

/// Decode an animated GIF.
///
/// We extract every frame and its delay so the UI can cycle through them.
fn load_gif(path: &Path) -> Result<DecodedImage> {
    use image::codecs::gif::GifDecoder;
    use image::AnimationDecoder;

    let file = BufReader::new(fs::File::open(path).context("Cannot open GIF file")?);
    let decoder = GifDecoder::new(file).context("Failed to decode GIF")?;

    let frames: Vec<_> = decoder
        .into_frames()
        .collect::<image::ImageResult<Vec<_>>>()
        .context("Failed to read GIF frames")?;

    if frames.is_empty() {
        anyhow::bail!("GIF contains no frames");
    }

    let mut color_images = Vec::with_capacity(frames.len());
    let mut delays = Vec::with_capacity(frames.len());

    for frame in &frames {
        let delay_cs = frame.delay().numer_denom_ms();
        // numer_denom_ms returns (numerator, denominator) in milliseconds
        let delay_secs = delay_cs.0 as f64 / delay_cs.1.max(1) as f64 / 1000.0;
        // Minimum 33ms ≈ 30 FPS so animation doesn't break
        let delay_secs = delay_secs.max(1.0 / 30.0);

        let buffer = frame.buffer();
        color_images.push(rgba_to_color_image(buffer));
        delays.push(delay_secs);
    }

    // Single-frame GIFs are treated as static
    if frames.len() == 1 {
        Ok(DecodedImage::Static(color_images.swap_remove(0)))
    } else {
        Ok(DecodedImage::Animated {
            frames: color_images,
            delays,
        })
    }
}

/// Render an SVG into a raster image using `resvg` / `usvg`.
fn load_svg(path: &Path) -> Result<DecodedImage> {
    let svg_data = fs::read(path).context("Cannot read SVG file")?;

    let tree = usvg::Tree::from_data(&svg_data, &usvg::Options::default())
        .context("Failed to parse SVG")?;

    let size = tree.size();
    if size.width() < 1.0 || size.height() < 1.0 {
        anyhow::bail!("SVG has zero dimensions");
    }

    let w = size.width().ceil() as u32;
    let h = size.height().ceil() as u32;

    let mut pixmap = tiny_skia::Pixmap::new(w, h).context("Cannot create pixmap")?;

    resvg::render(&tree, tiny_skia::Transform::default(), &mut pixmap.as_mut());

    // resvg::Pixmap stores premultiplied BGRA — convert to egui::ColorImage
    let pixels = pixmap.data();
    let mut egui_pixels = Vec::with_capacity((w * h) as usize);

    for chunk in pixels.chunks(4) {
        let b = chunk[0];
        let g = chunk[1];
        let r = chunk[2];
        let a = chunk[3];
        egui_pixels.push(rgba_to_color32(r, g, b, a));
    }

    let color_image = egui::ColorImage {
        size: [w as usize, h as usize],
        pixels: egui_pixels,
    };

    Ok(DecodedImage::Static(color_image))
}

// ---------------------------------------------------------------------------
// Colour conversion helpers
// ---------------------------------------------------------------------------

/// Convert an `image::RgbaImage` (straight alpha) into an `egui::ColorImage`.
fn rgba_to_color_image(rgba: &image::RgbaImage) -> egui::ColorImage {
    let w = rgba.width() as usize;
    let h = rgba.height() as usize;
    let mut pixels = Vec::with_capacity(w * h);

    for (_x, _y, p) in rgba.enumerate_pixels() {
        pixels.push(rgba_to_color32(p[0], p[1], p[2], p[3]));
    }

    egui::ColorImage {
        size: [w, h],
        pixels,
    }
}

/// Convert separate R/G/B/A bytes (straight alpha) to `egui::Color32`
/// using premultiplied alpha (egui's internal representation).
#[inline]
fn rgba_to_color32(r: u8, g: u8, b: u8, a: u8) -> Color32 {
    if a == 255 {
        Color32::from_rgb(r, g, b)
    } else if a == 0 {
        Color32::TRANSPARENT
    } else {
        // Premultiply
        let r = (r as u16 * a as u16 / 255) as u8;
        let g = (g as u16 * a as u16 / 255) as u8;
        let b = (b as u16 * a as u16 / 255) as u8;
        Color32::from_rgba_premultiplied(r, g, b, a)
    }
}

// ---------------------------------------------------------------------------
// Misc
// ---------------------------------------------------------------------------

impl fmt::Display for ImageInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} - {} x {} - {}",
            self.file_name,
            self.dimensions.0,
            self.dimensions.1,
            format_file_size(self.file_size)
        )
    }
}

/// Human-readable file size.
pub fn format_file_size(size: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];
    if size == 0 {
        return "0 B".into();
    }
    let mut s = size as f64;
    let mut idx = 0;
    while s >= 1024.0 && idx < UNITS.len() - 1 {
        s /= 1024.0;
        idx += 1;
    }
    if idx == 0 {
        format!("{} {}", s as u64, UNITS[idx])
    } else {
        format!("{:.1} {}", s, UNITS[idx])
    }
}
