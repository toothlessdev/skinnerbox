use serde::{Deserialize, Serialize};

/// A point on the canvas in zoom-1 pixels.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
pub struct GraphNodePosition {
    pub x: f32,
    pub y: f32,
}
