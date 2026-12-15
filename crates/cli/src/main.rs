//! `skinnerbox-graph`: lets an agent read and update the task graph the app shows.

mod add_options;
mod tree_printer;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Context as _, bail};
use skinnerbox_domain::graph::{GraphNodePosition, TaskGraph, TaskStatus, parse_node_path};
use skinnerbox_graph_update::{GRAPH_FILE, find_graph_file, read_graph_file, update_graph_file};

use add_options::AddOptions;

const USAGE: &str = "\
usage: skinnerbox-graph [--file <graph.json>] <command>

Node paths are ids from the top graph down: `graph-view/persist`.

commands:
  show [path]                        print the graph (or one node's sub-graph) as a tree
  status <path> <status>             todo | in_progress | blocked | done | failed
  link <path> <session-id>           link a Claude Code session to the node
  unlink <path>                      remove the linked session
  add <path> --title <title> [--description <text>] [--depends-on <id,id>] [--status <status>]
                                     add a node; its parent is the path without the last id
  remove <path>                      remove a node and every dependency on it
  move <path> <x> <y>                pin the node's position on the canvas

Without --file, the nearest .skinnerbox/graph.json at or above the current directory.";

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match run(arguments) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("skinnerbox-graph: {error:#}");
            ExitCode::FAILURE
        }
    }
}

fn run(arguments: Vec<String>) -> anyhow::Result<()> {
    let (file, command) = split_file_option(arguments)?;
    let words: Vec<&str> = command.iter().map(String::as_str).collect();
    match words.as_slice() {
        [] | ["help" | "--help" | "-h"] => {
            println!("{USAGE}");
            Ok(())
        }
        ["show"] => show(&file, ""),
        ["show", path] => show(&file, path),
        ["status", path, status] => set_status(&file, path, status),
        ["link", path, session_id] => set_session(&file, path, Some((*session_id).to_owned())),
        ["unlink", path] => set_session(&file, path, None),
        ["add", path, options @ ..] => add(&file, path, options),
        ["remove", path] => remove(&file, path),
        ["move", path, x, y] => move_node(&file, path, x, y),
        _ => bail!("알 수 없는 명령입니다\n\n{USAGE}"),
    }
}

fn split_file_option(mut arguments: Vec<String>) -> anyhow::Result<(PathBuf, Vec<String>)> {
    if arguments.first().map(String::as_str) == Some("--file") {
        let file = arguments.get(1).context("--file 뒤에 경로가 필요합니다")?;
        let file = PathBuf::from(file);
        return Ok((file, arguments.split_off(2)));
    }
    let current_dir = std::env::current_dir()?;
    let file = find_graph_file(&current_dir).unwrap_or_else(|| current_dir.join(GRAPH_FILE));
    Ok((file, arguments))
}

fn show(file: &Path, path: &str) -> anyhow::Result<()> {
    let graph = read_graph_file(file)?;
    let node_path = parse_node_path(path);
    let subgraph: &TaskGraph = graph
        .subgraph(&node_path)
        .with_context(|| format!("{path} 에 하위 그래프가 없습니다"))?;
    print!("{}", tree_printer::print_tree(subgraph));
    Ok(())
}

fn parse_status(text: &str) -> anyhow::Result<TaskStatus> {
    TaskStatus::from_key(text).with_context(|| {
        format!("상태 {text} 를 모릅니다. todo, in_progress, blocked, done, failed 중 하나입니다")
    })
}

fn set_status(file: &Path, path: &str, status: &str) -> anyhow::Result<()> {
    let status = parse_status(status)?;
    update_graph_file(file, |graph| {
        graph.node_at_mut(&parse_node_path(path))?.status = status;
        Ok(())
    })?;
    println!("{path}: {}", status.key());
    Ok(())
}

fn set_session(file: &Path, path: &str, session_id: Option<String>) -> anyhow::Result<()> {
    let message = match &session_id {
        Some(id) => format!("{path}: session {id}"),
        None => format!("{path}: no session"),
    };
    update_graph_file(file, |graph| {
        graph.node_at_mut(&parse_node_path(path))?.session_id = session_id;
        Ok(())
    })?;
    println!("{message}");
    Ok(())
}

fn add(file: &Path, path: &str, options: &[&str]) -> anyhow::Result<()> {
    let node_path = parse_node_path(path);
    let (id, parent_path) = node_path
        .split_last()
        .context("추가할 노드의 id 가 필요합니다")?;
    let options = AddOptions::parse(options)?;
    let status = options.status.as_deref().map(parse_status).transpose()?;
    let node = options.into_node(id, status);
    update_graph_file(file, |graph| Ok(graph.add_node(parent_path, node)?))?;
    println!("{path}: added");
    Ok(())
}

fn remove(file: &Path, path: &str) -> anyhow::Result<()> {
    update_graph_file(file, |graph| Ok(graph.remove_node(&parse_node_path(path))?))?;
    println!("{path}: removed");
    Ok(())
}

fn move_node(file: &Path, path: &str, x: &str, y: &str) -> anyhow::Result<()> {
    let position = GraphNodePosition {
        x: x.parse()
            .with_context(|| format!("x 좌표 {x} 가 숫자가 아닙니다"))?,
        y: y.parse()
            .with_context(|| format!("y 좌표 {y} 가 숫자가 아닙니다"))?,
    };
    update_graph_file(file, |graph| {
        graph.node_at_mut(&parse_node_path(path))?.position = Some(position);
        Ok(())
    })?;
    println!("{path}: moved to {x}, {y}");
    Ok(())
}
