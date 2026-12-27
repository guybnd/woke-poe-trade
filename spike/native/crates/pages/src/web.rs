//! Downloads from other sites, for the app itself.
use std::sync::Arc;
use std::time::Duration;
use woke_net::http::{Request, Response};

/// One call to a site; the app's own connection, or a test's.
pub type Fetch = Arc<dyn Fn(&Request) -> Result<Response, String> + Send + Sync>;

/// `None`: no answer within `wait`. The call is left to end by itself.
pub fn within(fetch: &Fetch, req: Request, wait: Duration) -> Option<Result<Response, String>> {
    let (tell, told) = std::sync::mpsc::channel();
    let fetch = fetch.clone();
    woke_base::spawn("page request", move || { let _ = tell.send(fetch(&req)); });
    told.recv_timeout(wait).ok()
}
