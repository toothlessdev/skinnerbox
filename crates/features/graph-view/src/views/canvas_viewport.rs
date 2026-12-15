use gpui::{Pixels, Point, point, px};

/// Pan and zoom of the canvas. Graph positions are in zoom-1 pixels; the viewport maps
/// them to window pixels.
#[derive(Clone, Copy, Debug)]
pub struct CanvasViewport {
    pub offset: Point<Pixels>,
    pub zoom: f32,
}

impl CanvasViewport {
    const MIN_ZOOM: f32 = 0.4;
    const MAX_ZOOM: f32 = 1.8;
    pub const ZOOM_STEP: f32 = 1.2;

    pub fn initial() -> Self {
        Self {
            offset: point(px(96.), px(150.)),
            zoom: 1.,
        }
    }

    pub fn to_screen(self, position: Point<Pixels>) -> Point<Pixels> {
        point(
            self.offset.x + position.x * self.zoom,
            self.offset.y + position.y * self.zoom,
        )
    }

    pub fn pan(&mut self, delta: Point<Pixels>) {
        self.offset += delta;
    }

    /// Zooms by `factor` while keeping the graph point under `anchor` where it is.
    pub fn zoom_around(&mut self, anchor: Point<Pixels>, factor: f32) {
        let next_zoom = (self.zoom * factor).clamp(Self::MIN_ZOOM, Self::MAX_ZOOM);
        let scale = next_zoom / self.zoom;
        self.offset = point(
            anchor.x - (anchor.x - self.offset.x) * scale,
            anchor.y - (anchor.y - self.offset.y) * scale,
        );
        self.zoom = next_zoom;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zoom_keeps_the_anchor_in_place() {
        let mut viewport = CanvasViewport::initial();
        let anchor = point(px(400.), px(300.));
        let graph_point = point(
            (anchor.x - viewport.offset.x) / viewport.zoom,
            (anchor.y - viewport.offset.y) / viewport.zoom,
        );
        viewport.zoom_around(anchor, 1.5);
        let moved = viewport.to_screen(graph_point);
        assert!((f32::from(moved.x) - 400.).abs() < 0.01);
        assert!((f32::from(moved.y) - 300.).abs() < 0.01);
    }
}
