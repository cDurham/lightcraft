//! LightCraft open in a browser tab, as a [`Backend`].
//!
//! The tab has no file system: a picture comes back in its reply and is written here. Everything else runs in the
//! tab as it is, and an export goes where the tab's exports go.

use std::time::Duration;

use craft_tab_link::TabLink;
use serde_json::{Value, json};

use crate::backend::{Backend, desktop_method};
use crate::base64_decode;

/// How long one call may take in the tab. An export of several photos runs there in one piece.
const WAIT: Duration = Duration::from_secs(600);

/// The LightCraft tab linked to `link`.
pub struct Tab {
    link: TabLink,
}

impl Tab {
    /// A backend for whichever tab is linked when a call is made.
    pub fn new(link: TabLink) -> Self {
        Self { link }
    }
}

impl Backend for Tab {
    fn call(&mut self, method: &str, mut params: Value) -> Result<Value, String> {
        let method = desktop_method(method, &params);
        let picture = if matches!(method, "ui.screenshot" | "ui.render") {
            params.as_object_mut().and_then(|p| p.remove("path")).and_then(|path| path.as_str().map(str::to_owned))
        } else {
            None
        };
        let mut reply = self.link.call(method, params, WAIT)?;
        if let Some(path) = picture {
            let bytes = reply.get("pngBase64").and_then(Value::as_str).and_then(base64_decode).ok_or("the browser tab sent no picture")?;
            lightcraft_engine::export::write_file(&path, &bytes)?;
            if let Some(reply) = reply.as_object_mut() {
                reply.remove("pngBase64");
                reply.remove("data");
                reply.insert("path".into(), json!(path));
            }
        }
        Ok(reply)
    }

    fn has_ui(&self) -> bool {
        true
    }

    fn describe(&self) -> String {
        format!("a browser tab linked to {}", self.link.addr())
    }
}
