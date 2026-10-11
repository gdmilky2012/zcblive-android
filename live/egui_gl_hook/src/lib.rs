//! Platform backends for drawing egui on top of Geometry Dash.
//!
//! * Windows: hooks `wglSwapBuffers` and the window procedure (see `win.rs`).
//! * Android: draws from `CCDirector::drawScene` on the GL thread and receives
//!   touches forwarded by the C++ side (see `android.rs`).
#![allow(static_mut_refs)]

#[cfg(windows)]
mod win;
#[cfg(windows)]
pub use win::*;

/// Only needed on Android (see `android.rs`).
#[cfg(windows)]
pub fn clear_block_rects() {}

/// Only needed on Android (see `android.rs`).
#[cfg(windows)]
pub fn add_block_rect(_rect: egui::Rect) {}

#[cfg(target_os = "android")]
mod android;
#[cfg(target_os = "android")]
pub use android::*;
