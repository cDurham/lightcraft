//! `window.lightcraft`: the page command API (`craft-web-api`) over the app's own control channel, the one the
//! desktop control server drives (`docs/control-protocol.md`). Its `link` lets `lightcraft-cli mcp --tab` drive
//! this tab.

use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::AtomicU8;
use std::sync::mpsc::{Receiver, channel};

use craft_web_api::methods::Methods;
use craft_web_api::page::{self, PageApi, Request};
use lightcraft_ui_egui::ControlRequest;

/// Releases a request nobody waits for any more: the app skips it if it has not started it, instead of running a
/// command the caller was told had failed.
struct Release(Arc<AtomicU8>);

impl Drop for Release {
    fn drop(&mut self) {
        ControlRequest::abandon(&self.0);
    }
}

/// Puts the API on `window.lightcraft`, beside the `command` already there, and returns the requests for
/// [`lightcraft_ui_egui::LightcraftApp::with_control`].
pub fn install(ctx: egui::Context) -> Receiver<ControlRequest> {
    let (queue, requests) = channel();
    let request: Request = Rc::new(move |method, params| {
        let (control, reply) = ControlRequest::new(method, params);
        let release = Release(control.state.clone());
        // A request that can't be sent is dropped, which its reply says.
        let _ = queue.send(control);
        ctx.request_repaint();
        Box::pin(async move {
            let reply = page::reply(reply).await;
            drop(release);
            reply
        })
    });
    let methods = Methods { doc_inspect: None, ..Methods::default() };
    if let Err(e) = Rc::new(PageApi::new("lightcraft", methods, request)).install() {
        log::warn!("lightcraft: the page command API is missing: {e:?}");
    }
    requests
}
