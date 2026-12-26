//! The few parts of `eframe` that `src/gfx` uses, for the web game: a
//! painter that only keeps the 3D view's callbacks, for the page to run
//! with its own WebGL context.

pub use glow;

pub mod egui {
    use std::any::Any;
    use std::cell::RefCell;
    use std::sync::Arc;

    #[derive(Debug, Clone, Copy, PartialEq, Default)]
    pub struct Vec2 {
        pub x: f32,
        pub y: f32,
    }
    pub fn vec2(x: f32, y: f32) -> Vec2 {
        Vec2 { x, y }
    }

    #[derive(Debug, Clone, Copy, PartialEq, Default)]
    pub struct Pos2 {
        pub x: f32,
        pub y: f32,
    }
    impl Pos2 {
        pub fn new(x: f32, y: f32) -> Pos2 {
            Pos2 { x, y }
        }
    }

    #[derive(Debug, Clone, Copy, PartialEq, Default)]
    pub struct Rect {
        pub min: Pos2,
        pub max: Pos2,
    }
    impl Rect {
        pub fn from_min_size(min: Pos2, size: Vec2) -> Rect {
            Rect {
                min,
                max: Pos2::new(min.x + size.x, min.y + size.y),
            }
        }
        pub fn left(&self) -> f32 {
            self.min.x
        }
        pub fn top(&self) -> f32 {
            self.min.y
        }
        pub fn width(&self) -> f32 {
            self.max.x - self.min.x
        }
        pub fn height(&self) -> f32 {
            self.max.y - self.min.y
        }
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct Color32(pub [u8; 3]);
    impl Color32 {
        pub const fn from_rgb(r: u8, g: u8, b: u8) -> Color32 {
            Color32([r, g, b])
        }
        pub fn r(&self) -> u8 {
            self.0[0]
        }
        pub fn g(&self) -> u8 {
            self.0[1]
        }
        pub fn b(&self) -> u8 {
            self.0[2]
        }
    }

    pub struct ViewportInPixels {
        pub left_px: i32,
        pub top_px: i32,
        pub from_bottom_px: i32,
        pub width_px: i32,
        pub height_px: i32,
    }

    pub struct PaintCallbackInfo {
        pub viewport: Rect,
        pub clip_rect: Rect,
        pub pixels_per_point: f32,
        pub screen_size_px: [u32; 2],
    }
    impl PaintCallbackInfo {
        fn pixels(&self, r: &Rect) -> ViewportInPixels {
            let k = self.pixels_per_point;
            let px = |v: f32| (v * k).round() as i32;
            let (l, t, rt, b) = (px(r.min.x), px(r.min.y), px(r.max.x), px(r.max.y));
            ViewportInPixels {
                left_px: l,
                top_px: t,
                from_bottom_px: self.screen_size_px[1] as i32 - b,
                width_px: rt - l,
                height_px: b - t,
            }
        }
        pub fn viewport_in_pixels(&self) -> ViewportInPixels {
            self.pixels(&self.viewport)
        }
        pub fn clip_rect_in_pixels(&self) -> ViewportInPixels {
            self.pixels(&self.clip_rect)
        }
    }

    pub struct PaintCallback {
        pub rect: Rect,
        pub callback: Arc<dyn Any>,
    }

    /// Keeps what is to be painted, in order.
    #[derive(Default)]
    pub struct Painter {
        pub clip: Rect,
        pub painted: RefCell<Vec<PaintCallback>>,
    }
    impl Painter {
        pub fn add(&self, c: PaintCallback) {
            self.painted.borrow_mut().push(c);
        }
        pub fn clip_rect(&self) -> Rect {
            self.clip
        }
    }
}

pub mod egui_glow {
    use super::egui::PaintCallbackInfo;
    use std::sync::Arc;

    pub struct Painter {
        gl: Arc<glow::Context>,
    }
    impl Painter {
        pub fn new(gl: Arc<glow::Context>) -> Painter {
            Painter { gl }
        }
        pub fn gl(&self) -> &Arc<glow::Context> {
            &self.gl
        }
    }

    type Paint = dyn Fn(PaintCallbackInfo, &Painter);

    pub struct CallbackFn {
        f: Box<Paint>,
    }
    impl CallbackFn {
        pub fn new(f: impl Fn(PaintCallbackInfo, &Painter) + 'static) -> CallbackFn {
            CallbackFn { f: Box::new(f) }
        }
        pub fn paint(&self, info: PaintCallbackInfo, painter: &Painter) {
            (self.f)(info, painter)
        }
    }
}
