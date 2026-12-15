//! Checks the crate dependency direction: app/cli -> features -> domain, and app/features -> ui.
//! Cargo already refuses imports that are not declared, so checking `Cargo.toml` is enough.

use std::path::Path;
use std::process::Command;

use serde_json::Value;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Layer {
    App,
    Cli,
    Feature,
    Domain,
    Ui,
    Tool,
}

impl Layer {
    fn from_manifest(relative_manifest: &Path) -> Option<Self> {
        let mut components = relative_manifest.iter().filter_map(|part| part.to_str());
        match (components.next(), components.next()) {
            (Some("crates"), Some("app")) => Some(Self::App),
            (Some("crates"), Some("cli")) => Some(Self::Cli),
            (Some("crates"), Some("features")) => Some(Self::Feature),
            (Some("crates"), Some("domain")) => Some(Self::Domain),
            (Some("crates"), Some("ui")) => Some(Self::Ui),
            (Some("xtask"), _) => Some(Self::Tool),
            _ => None,
        }
    }

    fn allowed_workspace_dependencies(self) -> &'static [Self] {
        match self {
            Self::App => &[Self::Feature, Self::Domain, Self::Ui],
            Self::Cli => &[Self::Feature, Self::Domain],
            Self::Feature => &[Self::Domain, Self::Ui],
            Self::Domain | Self::Ui | Self::Tool => &[],
        }
    }

    fn banned_crates(self) -> &'static [&'static str] {
        match self {
            Self::Domain => &["gpui", "gpui_platform"],
            Self::Cli => &["gpui", "gpui_platform"],
            Self::App | Self::Feature | Self::Ui | Self::Tool => &[],
        }
    }
}

struct Package {
    name: String,
    layer: Option<Layer>,
    dependencies: Vec<Dependency>,
}

struct Dependency {
    name: String,
    layer: Option<Layer>,
    is_workspace: bool,
}

pub fn check() -> bool {
    eprintln!("$ cargo xtask layers");
    let Some(metadata) = read_metadata() else {
        eprintln!("cargo metadata failed");
        return false;
    };
    let root = Path::new(metadata["workspace_root"].as_str().unwrap_or_default());
    let packages = read_packages(&metadata, root);
    let violations: Vec<String> = packages.iter().flat_map(find_violations).collect();
    for violation in &violations {
        eprintln!("layers: {violation}");
    }
    violations.is_empty()
}

fn read_metadata() -> Option<Value> {
    let output = Command::new("cargo")
        .args(["metadata", "--format-version", "1", "--no-deps"])
        .output()
        .ok()?;
    serde_json::from_slice(&output.stdout).ok()
}

fn read_packages(metadata: &Value, root: &Path) -> Vec<Package> {
    let layer_of = |path: &str| {
        Path::new(path)
            .strip_prefix(root)
            .ok()
            .and_then(Layer::from_manifest)
    };
    let packages = metadata["packages"].as_array().cloned().unwrap_or_default();
    packages
        .iter()
        .map(|package| Package {
            name: package["name"].as_str().unwrap_or_default().to_owned(),
            layer: layer_of(package["manifest_path"].as_str().unwrap_or_default()),
            dependencies: read_dependencies(package, &layer_of),
        })
        .collect()
}

fn read_dependencies(package: &Value, layer_of: &dyn Fn(&str) -> Option<Layer>) -> Vec<Dependency> {
    let dependencies = package["dependencies"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    dependencies
        .iter()
        .map(|dependency| {
            let path = dependency["path"].as_str();
            Dependency {
                name: dependency["name"].as_str().unwrap_or_default().to_owned(),
                layer: path.and_then(|path| layer_of(&format!("{path}/Cargo.toml"))),
                is_workspace: path.is_some(),
            }
        })
        .collect()
}

fn find_violations(package: &Package) -> Vec<String> {
    let Some(layer) = package.layer else {
        return vec![format!(
            "{} is outside crates/{{app,cli,features,domain,ui}}",
            package.name
        )];
    };
    package
        .dependencies
        .iter()
        .filter(|dependency| !is_allowed(layer, dependency))
        .map(|dependency| {
            format!(
                "{} ({layer:?}) must not depend on {}",
                package.name, dependency.name
            )
        })
        .collect()
}

fn is_allowed(layer: Layer, dependency: &Dependency) -> bool {
    if layer.banned_crates().contains(&dependency.name.as_str()) {
        return false;
    }
    if !dependency.is_workspace {
        return true;
    }
    dependency.layer.is_some_and(|dependency_layer| {
        layer
            .allowed_workspace_dependencies()
            .contains(&dependency_layer)
    })
}
