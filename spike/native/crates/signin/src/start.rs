//! What a start goes out over.
use crate::Open;
use std::sync::Arc;
use woke_net::http::Transport;
use woke_net::saved::Saved;

/// The three ways the service has to the site.
pub struct Web {
    pub main: Arc<dyn Transport>,
    pub probe: Arc<dyn Transport>,
    pub open: Option<Open>,
}
/// A test's start, with saved answers, has none that is real: `real` isn't even asked for one.
pub fn web(saved: Option<Saved>, real: impl Fn() -> Result<Arc<dyn Transport>, String>, open: Open) -> Result<Web, String> {
    if let Some(saved) = saved {
        let all: Arc<dyn Transport> = Arc::new(saved);
        return Ok(Web { main: all.clone(), probe: all, open: None })
    }
    // Two, each with cookies of its own.
    Ok(Web { main: real()?, probe: real()?, open: Some(open) })
}
