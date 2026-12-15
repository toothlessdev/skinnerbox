use gpui::{Bounds, Pixels, Point, Window, fill, point, px, size};

use crate::theme;

const GRID_GAP: f32 = 22.;
const DOT_SIZE: f32 = 1.5;

/// Paints the canvas dots. `offset` is the pan, so the dots move with the graph.
pub fn paint_dot_grid(
    bounds: Bounds<Pixels>,
    offset: Point<Pixels>,
    zoom: f32,
    window: &mut Window,
) {
    let gap = GRID_GAP * zoom;
    if gap < 6. {
        return;
    }
    let start_x = f32::from(offset.x).rem_euclid(gap);
    let start_y = f32::from(offset.y).rem_euclid(gap);
    let width = f32::from(bounds.size.width);
    let height = f32::from(bounds.size.height);
    let dot = size(px(DOT_SIZE), px(DOT_SIZE));

    let mut y = start_y;
    while y < height {
        let mut x = start_x;
        while x < width {
            let origin = bounds.origin + point(px(x), px(y));
            window.paint_quad(fill(Bounds::new(origin, dot), theme::canvas_dot()));
            x += gap;
        }
        y += gap;
    }
}
