use gpui::{
    AnyElement, App, Bounds, ElementId, GlobalElementId, InspectorElementId, IntoElement, LayoutId,
    Pixels, Window, prelude::*,
};

const BASE_REM: f32 = 16.;

/// Lays out and paints its child with a scaled rem size, so every rem-based style
/// (text size, padding, radius) zooms with the canvas.
pub struct ZoomScope {
    zoom: f32,
    child: AnyElement,
}

pub fn zoom_scope(zoom: f32, child: impl IntoElement) -> ZoomScope {
    ZoomScope {
        zoom,
        child: child.into_any_element(),
    }
}

impl ZoomScope {
    fn rem_size(&self) -> Option<Pixels> {
        Some(gpui::px(BASE_REM * self.zoom))
    }
}

impl Element for ZoomScope {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let rem_size = self.rem_size();
        let layout_id =
            window.with_rem_size(rem_size, |window| self.child.request_layout(window, cx));
        (layout_id, ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let rem_size = self.rem_size();
        window.with_rem_size(rem_size, |window| {
            self.child.prepaint(window, cx);
        });
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        _prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let rem_size = self.rem_size();
        window.with_rem_size(rem_size, |window| self.child.paint(window, cx));
    }
}
