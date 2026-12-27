//! A layer of an app's own over a part of its activity's window: a native window for whatever draws into one, a
//! GPU's driver or a player of video, apart from what the activity itself draws.
//!
//! An activity's window is one surface, and has one who draws on it. Android puts several surfaces of an app over one
//! another without copying any; its Java apps have that as a `SurfaceView`. This is the same thing without a view: a
//! `SurfaceControl` under the root of the activity's window, and the native window that it shows.
//!
//! ```ignore
//! let layer = Layer::new(env, "video", (1080, 607))?;
//! player.draw_into(layer.window());                       // from any thread, for as long as it likes
//! layer.place(env, &activity, Place { left: 0, top: 210, width: 1080, height: 607 })?;
//! ```
//!
//! - **It is the app's own.** Android never takes it away, as it does an activity's window when the app is left: what
//!   draws into it need not be stopped in time, and at worst draws what nobody sees. The `NativeWindow` keeps it
//!   for as long as it is held.
//! - **It is part of the activity's window**, though: seen while that is, moved with it, gone from the screen with
//!   it. A window that comes back is another one, and the layer is placed again: at each `window_created` and
//!   `window_resized` of `oxidroid-activity`.
//! - **It hears nothing.** Touches on it come to the activity, in the window's pixels. Android gathers them for its own
//!   next frame, which a layer drawn at its own pace does not wait for: `touches_at_once`.
//! - **It is opaque**, and hides what the activity draws under it.
//!
//! The least Android is API 33.

#[cfg(target_os = "android")]
mod layer;

#[cfg(target_os = "android")]
pub use layer::{Layer, NativeWindow, touches_at_once};

/// Where a layer lies in its activity's window, in the window's pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    /// From the window's left edge.
    pub left: u32,
    /// From its top.
    pub top: u32,
    /// Pixels across.
    pub width: u32,
    /// Rows.
    pub height: u32,
}

impl Place {
    /// Whether a pixel of the window is the layer's.
    pub fn has(&self, x: f64, y: f64) -> bool {
        let within = |at: f64, from: u32, long: u32| {
            at >= f64::from(from) && at < f64::from(from) + f64::from(long)
        };
        within(x, self.left, self.width) && within(y, self.top, self.height)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_layer_has_its_own_pixels_and_no_other() {
        let place = Place {
            left: 10,
            top: 20,
            width: 30,
            height: 40,
        };
        for (x, y, its) in [
            (10.0, 20.0, true),
            (39.9, 59.9, true),
            (40.0, 30.0, false),
            (15.0, 60.0, false),
            (9.9, 30.0, false),
            (15.0, 19.9, false),
        ] {
            assert_eq!(place.has(x, y), its, "{x}, {y}");
        }
    }
}
