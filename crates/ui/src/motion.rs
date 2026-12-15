//! Motion values shared by every screen. Durations follow size: a panel takes longer than
//! a list that unfolds. Enters only: GPUI cannot animate an element that is being removed,
//! so exits are instant.
//!
//! `with_animation` already jumps to the last frame when `App::reduce_motion` is set.

use std::time::Duration;

/// A dialog or a side panel coming in.
pub const PANEL_ENTER: Duration = Duration::from_millis(350);
/// A dim layer behind a dialog.
pub const SCRIM_ENTER: Duration = Duration::from_millis(200);
/// A list unfolding under its trigger.
pub const LIST_ENTER: Duration = Duration::from_millis(250);
/// One breath of a "working now" mark.
pub const LIVE_PULSE: Duration = Duration::from_millis(1600);
/// A slow breath needs few frames. Capping it keeps a canvas full of running tasks from
/// redrawing the window at the display's full rate.
pub const LIVE_PULSE_FPS: f32 = 15.;

/// How far a panel travels in, in pixels: enough to show the side it came from.
pub const PANEL_TRAVEL: f32 = 24.;
/// How far an unfolding list travels down from its trigger.
pub const LIST_TRAVEL: f32 = 8.;

/// `cubic-bezier(0.2, 0, 0, 1)`: starts fast and settles, for things entering.
pub fn ease_out(progress: f32) -> f32 {
    // Find the curve parameter whose x is `progress`, then return its y.
    let x_at = |s: f32| 3. * (1. - s) * (1. - s) * s * 0.2 + s * s * s;
    let y_at = |s: f32| 3. * (1. - s) * s * s + s * s * s;
    let (mut low, mut high) = (0_f32, 1_f32);
    for _ in 0..24 {
        let middle = (low + high) / 2.;
        if x_at(middle) < progress {
            low = middle;
        } else {
            high = middle;
        }
    }
    y_at((low + high) / 2.)
}

#[cfg(test)]
mod tests {
    use super::ease_out;

    #[test]
    fn starts_at_zero_ends_at_one_and_front_loads_the_motion() {
        assert!(ease_out(0.).abs() < 0.001);
        assert!((ease_out(1.) - 1.).abs() < 0.001);
        assert!(ease_out(0.3) > 0.6);
    }
}
