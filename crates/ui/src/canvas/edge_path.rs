use gpui::{Bounds, PathBuilder, Pixels, Point, Rgba, Window, fill, point, px, size};

use crate::theme;

/// One connection on the canvas, from a node's right handle to another's left handle.
#[derive(Clone, Copy, Debug)]
pub struct Edge {
    pub from: Point<Pixels>,
    pub to: Point<Pixels>,
    pub is_highlighted: bool,
}

const HANDLE_SIZE: f32 = 7.;

/// Paints a horizontal S-curve with round handles at both ends, like xyflow's bezier edge.
pub fn paint_edge(edge: Edge, zoom: f32, window: &mut Window) {
    let color = if edge.is_highlighted {
        theme::accent()
    } else {
        theme::edge()
    };
    let width = px(1.5 * zoom.max(0.6));
    let bend = px((f32::from(edge.to.x - edge.from.x).abs() * 0.5).max(40. * zoom));

    let mut builder = PathBuilder::stroke(width);
    builder.move_to(edge.from);
    builder.cubic_bezier_to(
        edge.to,
        point(edge.from.x + bend, edge.from.y),
        point(edge.to.x - bend, edge.to.y),
    );
    if let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }
    paint_handle(edge.from, color, zoom, window);
    paint_handle(edge.to, color, zoom, window);
}

fn paint_handle(center: Point<Pixels>, color: Rgba, zoom: f32, window: &mut Window) {
    let diameter = px(HANDLE_SIZE * zoom.max(0.6));
    let origin = point(center.x - diameter / 2., center.y - diameter / 2.);
    window.paint_quad(
        fill(
            Bounds::new(origin, size(diameter, diameter)),
            theme::surface(),
        )
        .corner_radii(diameter / 2.)
        .border_widths(px(1.5))
        .border_color(color),
    );
}
