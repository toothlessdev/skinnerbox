mod screens;

use std::path::PathBuf;
use std::sync::Arc;

use gpui::{App, Bounds, WindowBounds, WindowOptions, prelude::*, px, size};
use gpui_platform::application;
use skinnerbox_graph_update::find_graph_file;
use skinnerbox_session_run::AgentClaudeImpl;
use skinnerbox_ui::assets::Assets;
use skinnerbox_ui::components::text_input;

use screens::workspace_screen::WorkspaceScreen;

fn main() {
    let project_dir = project_dir_from_args();
    application().with_assets(Assets).run(move |cx: &mut App| {
        cx.bind_keys(text_input::key_bindings());
        let bounds = Bounds::centered(None, size(px(1320.), px(860.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            move |window, cx| {
                let agent = Arc::new(AgentClaudeImpl::new());
                cx.new(|cx| WorkspaceScreen::new(project_dir, agent, window, cx))
            },
        )
        .detach_and_log_err(cx);
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        let ignoring_other_apps = true;
        cx.activate(ignoring_other_apps);
    });
}

/// `skinnerbox [project dir]`. Without an argument, the project around the current
/// directory, if there is one; otherwise the sidebar opens the project used last.
fn project_dir_from_args() -> Option<PathBuf> {
    if let Some(dir) = std::env::args_os().nth(1) {
        return std::path::absolute(dir).ok();
    }
    let current_dir = std::env::current_dir().ok()?;
    let graph_file = find_graph_file(&current_dir)?;
    // `<project>/.skinnerbox/graph.json`
    Some(graph_file.parent()?.parent()?.to_path_buf())
}
