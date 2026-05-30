//! Main application state and egui rendering logic.
//!
//! Handles the full image viewing experience:
//! - Zoom / pan via scroll / drag
//! - Keyboard shortcuts
//! - File drag‑drop
//! - GIF animation
//! - Loading state machine (idle → loading → deferred → loaded)

use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Instant;

use egui::{
    Align2, Color32, Frame, Key, Modifiers, Pos2, Rect, TextureHandle, TextureOptions, Vec2,
};

use crate::image_loader::{self, DecodedImage, ImageInfo, LoadEvent};

// ===========================================================================
// GIF animation state
// ===========================================================================

struct GifAnimation {
    /// Raw RGBA pixels for every frame (kept so we can re‑create textures).
    frames: Vec<egui::ColorImage>,
    /// Display duration per frame (seconds).
    delays: Vec<f64>,
    /// Index of the currently displayed frame.
    current: usize,
    /// Accumulated time since the last frame switch.
    elapsed: f64,
}

impl GifAnimation {
    fn new(frames: Vec<egui::ColorImage>, delays: Vec<f64>) -> Self {
        Self {
            frames,
            delays,
            current: 0,
            elapsed: 0.0,
        }
    }

    /// Advance the animation by `dt` seconds.
    /// Returns `true` when the frame index changed (caller should update the
    /// texture).
    fn tick(&mut self, dt: f64) -> bool {
        if self.delays.is_empty() || self.frames.is_empty() {
            return false;
        }
        self.elapsed += dt;
        let mut changed = false;
        while self.elapsed >= self.delays[self.current] && self.delays[self.current] > 0.0 {
            self.elapsed -= self.delays[self.current];
            self.current = (self.current + 1) % self.frames.len();
            changed = true;
        }
        changed
    }

    fn current_frame(&self) -> &egui::ColorImage {
        &self.frames[self.current]
    }
}

// ===========================================================================
// Loaded image (texture exists)
// ===========================================================================

struct LoadedImage {
    texture: TextureHandle,
    info: ImageInfo,
    gif: Option<GifAnimation>,
    zoom: f32,
    pan: Vec2,
}

// ===========================================================================
// Deferred load result (raw pixels, waiting for egui::Context)
// ===========================================================================

struct DeferredLoad {
    color_image: egui::ColorImage,
    info: ImageInfo,
    gif_frames: Option<Vec<egui::ColorImage>>,
    gif_delays: Vec<f64>,
}

// ===========================================================================
// Top‑level state machine
// ===========================================================================

enum AppState {
    /// Welcome screen.
    Idle,
    /// Background thread is decoding the file.
    Loading,
    /// Raw pixel data received – waiting for the next `update()` to create the
    /// GPU texture (we need `egui::Context`).
    Deferred(DeferredLoad),
    /// Image is fully loaded and displayed.
    Loaded(LoadedImage),
    /// Something went wrong.
    Error(String),
}

// ===========================================================================
// Main application
// ===========================================================================

pub struct FulgurApp {
    state: AppState,
    rx: Option<mpsc::Receiver<LoadEvent>>,
    initial_path: Option<PathBuf>,
    /// Tracks the largest window size we have set, so we never shrink below it.
    max_window: Vec2,
    #[allow(dead_code)]
    _clock: Instant,
}

impl FulgurApp {
    pub fn new(initial_path: Option<PathBuf>) -> Self {
        Self {
            state: AppState::Idle,
            rx: None,
            initial_path: initial_path.filter(|p| p.exists()),
            max_window: Vec2::ZERO,
            _clock: Instant::now(),
        }
    }

    // ------------------------------------------------------------------
    // Image loading helpers
    // ------------------------------------------------------------------

    fn start_load(&mut self, path: PathBuf) {
        if !path.exists() {
            self.state = AppState::Error(format!("文件不存在: {}", path.display()));
            return;
        }
        self.state = AppState::Loading;
        self.rx = Some(image_loader::spawn_load(path));
    }

    fn poll_loader(&mut self) {
        let rx = match &self.rx {
            Some(rx) => rx,
            None => return,
        };
        match rx.try_recv() {
            Ok(LoadEvent::Success(result)) => {
                self.state = Self::deferred_from_result(result);
                self.rx = None;
            }
            Ok(LoadEvent::Error(msg)) => {
                self.state = AppState::Error(msg);
                self.rx = None;
            }
            Err(mpsc::TryRecvError::Empty) => {}
            Err(mpsc::TryRecvError::Disconnected) => {
                self.state = AppState::Error("后台线程意外终止".into());
                self.rx = None;
            }
        }
    }

    fn deferred_from_result(result: image_loader::LoadResult) -> AppState {
        let info = result.info;

        match result.decoded {
            DecodedImage::Static(img) => AppState::Deferred(DeferredLoad {
                color_image: img,
                info,
                gif_frames: None,
                gif_delays: vec![],
            }),
            DecodedImage::Animated { frames, delays } => {
                if frames.is_empty() {
                    AppState::Error("GIF 文件没有帧数据".into())
                } else {
                    AppState::Deferred(DeferredLoad {
                        color_image: frames[0].clone(),
                        info,
                        gif_frames: Some(frames),
                        gif_delays: delays,
                    })
                }
            }
        }
    }

    /// Transition `Deferred → Loaded` by creating the GPU texture.
    fn finalize_deferred(&mut self, ctx: &egui::Context) {
        let deferred = match &mut self.state {
            AppState::Deferred(_) => {
                let placeholder = AppState::Idle;
                let old = std::mem::replace(&mut self.state, placeholder);
                match old {
                    AppState::Deferred(d) => d,
                    _ => unreachable!(),
                }
            }
            _ => return,
        };

        let texture = ctx.load_texture(
            &deferred.info.file_name,
            deferred.color_image.clone(),
            TextureOptions::LINEAR,
        );

        let gif = deferred
            .gif_frames
            .map(|frames| GifAnimation::new(frames, deferred.gif_delays));

        // Resize the window to match the image dimensions,
        // capped at 90% of the monitor work area.
        let img_w = deferred.info.dimensions.0 as f32;
        let img_h = deferred.info.dimensions.1 as f32;

        // Use screen_rect() to get the monitor's full size.
        let monitor = ctx.screen_rect();
        let max_w = monitor.width() * 0.9;
        let max_h = monitor.height() * 0.9;

        // Scale down if the image is larger than the monitor.
        let scale = (max_w / img_w).min(max_h / img_h).min(1.0);
        let new_w = (img_w * scale).round();
        let new_h = (img_h * scale).round();

        // Only ever grow the window — never shrink.  This prevents the
        // window from getting smaller when progressively smaller images
        // are dropped (the user's reported bug).
        let new_w = new_w.max(self.max_window.x);
        let new_h = new_h.max(self.max_window.y);
        self.max_window = Vec2::new(new_w, new_h);

        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(
            egui::Vec2::new(new_w, new_h),
        ));

        self.state = AppState::Loaded(LoadedImage {
            texture,
            info: deferred.info,
            gif,
            zoom: scale,
            pan: Vec2::ZERO,
        });
    }

    // ------------------------------------------------------------------
    // Window title
    // ------------------------------------------------------------------

    fn update_title(&self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let title = match &self.state {
            AppState::Loaded(img) => format!(
                "{} - {} x {} - {}",
                img.info.file_name,
                img.info.dimensions.0,
                img.info.dimensions.1,
                image_loader::format_file_size(img.info.file_size),
            ),
            AppState::Idle => "Fulgur Viewer".into(),
            AppState::Loading => "Fulgur Viewer — 加载中…".into(),
            AppState::Error(_) => "Fulgur Viewer — 错误".into(),
            AppState::Deferred(_) => "Fulgur Viewer".into(),
        };
        ctx.send_viewport_cmd(egui::ViewportCommand::Title(title));
    }

    // ------------------------------------------------------------------
    // Keyboard shortcuts
    // ------------------------------------------------------------------

    fn handle_keyboard(&mut self, ctx: &egui::Context) {
        // Ctrl+W → close
        if ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::W)) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }

        let loaded = match &mut self.state {
            AppState::Loaded(img) => img,
            _ => return,
        };

        // Ctrl+= → zoom in
        if ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::Equals)) {
            loaded.zoom = (loaded.zoom * 1.25).clamp(0.01, 100.0);
        }
        // Ctrl+- → zoom out
        if ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::Minus)) {
            loaded.zoom = (loaded.zoom / 1.25).clamp(0.01, 100.0);
        }
        // Ctrl+0 (main keyboard or numpad) → reset to 100 %
        if ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::Num0)) {
            loaded.zoom = 1.0;
            loaded.pan = Vec2::ZERO;
        }
    }

    // ------------------------------------------------------------------
    // File drag‑drop
    // ------------------------------------------------------------------

    fn handle_drop(&mut self, ctx: &egui::Context) {
        let dropped = ctx.input_mut(|i| i.raw.dropped_files.clone());
        for file in &dropped {
            if let Some(path) = &file.path {
                if is_supported_extension(path) {
                    self.start_load(path.clone());
                    break;
                }
            }
        }
    }

    // ------------------------------------------------------------------
    // Viewport input (scroll to zoom, drag to pan)
    // ------------------------------------------------------------------

    fn handle_viewport_input(
        ctx: &egui::Context,
        response: &egui::Response,
        loaded: &mut LoadedImage,
    ) {
        // Scroll → zoom
        let scroll = ctx.input(|i| i.raw_scroll_delta);
        if scroll.y != 0.0 || scroll.x != 0.0 {
            let total = if scroll.y.abs() > scroll.x.abs() {
                scroll.y
            } else {
                scroll.x
            };
            let factor = 1.0 + total.abs() * 0.002;
            let factor = if total > 0.0 { factor } else { 1.0 / factor };
            loaded.zoom = (loaded.zoom * factor).clamp(0.01, 100.0);
        }

        // Left button drag → pan
        if response.dragged_by(egui::PointerButton::Primary) {
            loaded.pan += response.drag_delta();
        }
        // Middle button drag → pan
        if response.dragged_by(egui::PointerButton::Middle) {
            loaded.pan += response.drag_delta();
        }
    }

    // ------------------------------------------------------------------
    // Painting helpers
    // ------------------------------------------------------------------

    fn paint_drop_zone(&self, ui: &egui::Ui, rect: Rect) {
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            "拖拽图片到此处打开\n或使用命令行打开文件",
            egui::FontId::proportional(18.0),
            ui.style().visuals.text_color(),
        );
    }

    fn paint_loading(&self, ui: &egui::Ui, rect: Rect) {
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            "⟳ 加载中…",
            egui::FontId::proportional(18.0),
            ui.style().visuals.text_color(),
        );
    }

    fn paint_error(&self, ui: &egui::Ui, rect: Rect, msg: &str) {
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            msg,
            egui::FontId::proportional(16.0),
            Color32::RED,
        );
    }
}

// ===========================================================================
// eframe::App trait
// ===========================================================================

impl eframe::App for FulgurApp {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        // 1. Deferred → Loaded (needs ctx for texture creation).
        self.finalize_deferred(ctx);

        // 2. Poll background loader.
        self.poll_loader();

        // 3. Load file from CLI argument if present.
        if let Some(path) = self.initial_path.take() {
            self.start_load(path);
        }

        // 4. Keyboard shortcuts.
        self.handle_keyboard(ctx);

        // 5. File drag‑drop.
        self.handle_drop(ctx);

        // 6. Window title.
        self.update_title(ctx, frame);

        // 7. Central panel – image viewport.
        let error_copy = match &self.state {
            AppState::Error(msg) => Some(msg.clone()),
            _ => None,
        };
        let is_deferred = matches!(&self.state, AppState::Deferred(_));

        egui::CentralPanel::default()
            .frame(Frame::none().fill(ctx.style().visuals.window_fill()))
            .show(ctx, |ui| {
                let (response, painter) =
                    ui.allocate_painter(ui.available_size(), egui::Sense::drag());

                match &mut self.state {
                    AppState::Idle => self.paint_drop_zone(ui, response.rect),
                    AppState::Loading => self.paint_loading(ui, response.rect),
                    AppState::Error(_) => {
                        if let Some(ref msg) = error_copy {
                            self.paint_error(ui, response.rect, msg);
                        }
                    }
                    AppState::Loaded(ref mut loaded) => {
                        // Viewport controls (zoom / pan).
                        Self::handle_viewport_input(ctx, &response, loaded);

                        // Render image.
                        let tex_size = Vec2::new(
                            loaded.texture.size()[0] as f32,
                            loaded.texture.size()[1] as f32,
                        );
                        let scaled = tex_size * loaded.zoom;
                        let rect =
                            Rect::from_center_size(response.rect.center() + loaded.pan, scaled);

                        painter
                            .with_clip_rect(response.rect)
                            .image(
                                loaded.texture.id(),
                                rect,
                                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                                Color32::WHITE,
                            );

                        // GIF animation tick (inlined to avoid borrow issues).
                        if let Some(gif) = &mut loaded.gif {
                            let dt = ctx.input(|i| i.unstable_dt) as f64;
                            if gif.tick(dt) {
                                let new_tex = ctx.load_texture(
                                    &loaded.info.file_name,
                                    gif.current_frame().clone(),
                                    TextureOptions::LINEAR,
                                );
                                loaded.texture = new_tex;
                            }
                        }
                    }
                    AppState::Deferred(_) if is_deferred => {
                        self.paint_loading(ui, response.rect);
                    }
                    _ => {}
                }
            });

        // 8. Keep repainting while a GIF is playing.
        if matches!(&self.state, AppState::Loaded(img) if img.gif.is_some()) {
            ctx.request_repaint();
        }
    }
}

// ===========================================================================
// Utility functions
// ===========================================================================

/// Image file extensions we can open.
const SUPPORTED_EXTENSIONS: &[&str] = &[
    "png", "jpg", "jpeg", "gif", "webp", "bmp", "tiff", "tif", "ico", "avif", "svg", "svgz",
];

fn is_supported_extension(path: &std::path::Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_lowercase())
        .is_some_and(|e| SUPPORTED_EXTENSIONS.contains(&e.as_str()))
}

