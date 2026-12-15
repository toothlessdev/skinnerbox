use std::borrow::Cow;

use gpui::{AssetSource, SharedString};

/// `("icons/<name>.svg", <file bytes>)`, read from `ui/assets/icons` at build time.
macro_rules! icon {
    ($name:literal) => {
        (
            concat!("icons/", $name, ".svg"),
            include_bytes!(concat!("../assets/icons/", $name, ".svg")),
        )
    };
}

/// The icons the app draws, built into the binary.
const EMBEDDED: [(&str, &[u8]); 15] = [
    icon!("arrow-up"),
    icon!("check"),
    icon!("chevron-down"),
    icon!("chevron-right"),
    icon!("close"),
    icon!("copy"),
    icon!("file-pen"),
    icon!("hand"),
    icon!("layers"),
    icon!("message-plus"),
    icon!("minus"),
    icon!("plus"),
    icon!("scan"),
    icon!("shield-alert"),
    icon!("shield-check"),
];

/// Give this to `Application::with_assets` so `svg().path("icons/…")` finds its file.
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> anyhow::Result<Option<Cow<'static, [u8]>>> {
        let bytes = EMBEDDED
            .iter()
            .find(|(name, _)| *name == path)
            .map(|(_, bytes)| Cow::Borrowed(*bytes));
        Ok(bytes)
    }

    fn list(&self, path: &str) -> anyhow::Result<Vec<SharedString>> {
        Ok(EMBEDDED
            .iter()
            .filter(|(name, _)| name.starts_with(path))
            .map(|(name, _)| SharedString::from(*name))
            .collect())
    }
}
