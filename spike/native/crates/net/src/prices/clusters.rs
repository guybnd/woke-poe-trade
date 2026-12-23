//! poe.ninja's cluster jewel page, for the loot filter (cluster-ninja.ts): one
//! request, asked for when the filter needs it and at most hourly. The price
//! book has no cluster jewels.
use crate::client::Client;
use crate::http::Request;
use crate::job::{Job, lock};
use crate::js::encode_uri_component;
use std::sync::{Arc, Mutex};

const FRESH_MS: f64 = 60. * 60. * 1000.;
/// A failed try waits this long before the next.
const AGAIN_MS: f64 = 5. * 60. * 1000.;

#[derive(Default)]
struct State {
    league: String,
    /// The page as it was sent, and when.
    page: Option<(Arc<str>, f64)>,
    failed: Option<f64>,
    loading: bool,
}

#[derive(Clone)]
pub struct Clusters {
    client: Client,
    state: Arc<Mutex<State>>,
    changed: Arc<dyn Fn() + Send + Sync>,
}

pub fn path(league: &str) -> String {
    format!("/poe1/api/economy/stash/current/item/overview?league={}&type=ClusterJewel", encode_uri_component(league))
}

impl Clusters {
    /// `changed` is called from a worker thread when a new page is in.
    pub fn new(client: &Client, changed: impl Fn() + Send + Sync + 'static) -> Clusters {
        Clusters { client: client.clone(), state: Arc::default(), changed: Arc::new(changed) }
    }
    /// This league's page as last sent, if any; asks for a new one when it's due. PoE 1 only.
    pub fn page(&self, league: &str) -> Option<Arc<str>> {
        let now = self.client.now();
        let mut s = lock(&self.state);
        if s.league != league {
            *s = State { league: league.into(), ..State::default() };
        }
        let fresh = s.page.as_ref().is_some_and(|p| now - p.1 < FRESH_MS);
        let waits = s.failed.is_some_and(|at| now - at < AGAIN_MS);
        if !league.is_empty() && !fresh && !waits && !s.loading {
            s.loading = true;
            self.load(league.into());
        }
        s.page.as_ref().map(|p| p.0.clone())
    }
    fn load(&self, league: String) {
        let (me, asked) = (self.clone(), league.clone());
        let _ = Job::<String>::start(
            move |_| {
                let answer = me.client.0.transport.send(&Request::get("poe.ninja", path(&asked)))?;
                if !answer.ok() {
                    return Err(format!("poe.ninja answered {}", answer.status));
                }
                String::from_utf8(answer.body).map_err(|e| e.to_string())
            },
            {
                let me = self.clone();
                move |got| {
                    let good = got.is_ok();
                    {
                        let now = me.client.now();
                        let mut s = lock(&me.state);
                        // Another league picked meanwhile: its own request answers it.
                        if s.league != league {
                            return;
                        }
                        s.loading = false;
                        match got {
                            Ok(text) => (s.page, s.failed) = (Some((text.into(), now)), None),
                            Err(_) => s.failed = Some(now),
                        }
                    }
                    if good {
                        (me.changed)();
                    }
                }
            },
        );
    }
}
