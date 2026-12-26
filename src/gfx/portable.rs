//! What the 3D world needs of the system, in a form a web page has too: the
//! web game compiles this folder to WebAssembly, where the standard library
//! has no clock and no threads. In VeloForge these are the standard library's
//! own.

#[cfg(not(target_arch = "wasm32"))]
pub use std::{thread::scope, time::Instant};

#[cfg(target_arch = "wasm32")]
pub use web_time::Instant;

/// `std::thread::scope` where there are no threads: what is spawned is done
/// there and then.
#[cfg(target_arch = "wasm32")]
pub fn scope<R>(f: impl FnOnce(&Scope) -> R) -> R {
    f(&Scope)
}

#[cfg(target_arch = "wasm32")]
pub struct Scope;

#[cfg(target_arch = "wasm32")]
impl Scope {
    pub fn spawn<T>(&self, f: impl FnOnce() -> T) -> Done<T> {
        Done(f())
    }
}

#[cfg(target_arch = "wasm32")]
pub struct Done<T>(T);

#[cfg(target_arch = "wasm32")]
impl<T> Done<T> {
    pub fn join(self) -> Result<T, std::convert::Infallible> {
        Ok(self.0)
    }
}

/// The framebuffer being drawn into. (A web page's canvas is no framebuffer
/// of ours, and glow stops when asked about one it did not make.)
#[cfg(not(target_arch = "wasm32"))]
pub fn bound_framebuffer(gl: &eframe::glow::Context) -> Option<eframe::glow::Framebuffer> {
    use eframe::glow::{self, HasContext};
    unsafe { gl.get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING) }
}

#[cfg(target_arch = "wasm32")]
pub fn bound_framebuffer(_: &eframe::glow::Context) -> Option<eframe::glow::Framebuffer> {
    None
}
