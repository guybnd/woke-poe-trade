//! The travel request as the trade site must see it, for both games.
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use woke_net::client::SystemClock;
use woke_net::http::{Headers, Request, Response, Transport};
use woke_net::travel::Trip;
use woke_net::{Client, ClientOptions};

#[derive(Clone)]
struct Site { asked: Arc<Mutex<Vec<Request>>>, answers: Arc<Mutex<Vec<Result<Response, String>>>> }
impl Transport for Site {
    fn send(&self, req: &Request) -> Result<Response, String> {
        self.asked.lock().unwrap().push(req.clone());
        self.answers.lock().unwrap().remove(0)
    }
}
fn rig(poe2: bool, answers: Vec<Result<Response, String>>) -> (Client, Site) {
    let site = Site { asked: Arc::default(), answers: Arc::new(Mutex::new(answers)) };
    (Client::with(ClientOptions { poe2, ..Default::default() }, Box::new(site.clone()), Box::new(SystemClock::default())), site)
}
fn says(status: u16, body: Value) -> Result<Response, String> {
    Ok(Response { status, body: body.to_string().into_bytes(), ..Default::default() })
}
fn go(client: &Client) {
    // A pass that can't be read is for the site to decide.
    client.travel("pass").expect("a request").wait().unwrap();
}

#[test]
fn posts_as_the_sites_own_page() {
    for (poe2, path) in [(false, "/api/trade/whisper"), (true, "/api/trade2/whisper")] {
        let (client, site) = rig(poe2, vec![says(200, json!({ "success": false })), says(200, json!({ "success": true }))]);
        go(&client);
        assert_eq!(client.trips().get("pass"), Some(Trip::InDemand));
        go(&client);
        assert!(matches!(client.trips().get("pass"), Some(Trip::Travelling(_))));
        // The tick shows: a click sends nothing.
        assert!(client.travel("pass").is_none());
        let asked = site.asked.lock().unwrap();
        assert_eq!(asked.len(), 2);
        let first = &asked[0];
        assert_eq!((first.host.as_str(), first.path.as_str()), ("www.pathofexile.com", path));
        let sent = Headers::new(first.headers.iter().map(|(k, v)| (*k, v.clone())));
        for (name, value) in [("Origin", "https://www.pathofexile.com"), ("Referer", "https://www.pathofexile.com/trade"), ("X-Requested-With", "XMLHttpRequest")] {
            assert_eq!(sent.get(name).as_deref(), Some(value));
        }
        let body = |i: usize| serde_json::from_str::<Value>(asked[i].body.as_deref().unwrap()).unwrap();
        assert_eq!(body(0), json!({ "token": "pass" }));
        assert_eq!(body(1), json!({ "token": "pass", "continue": true }));
    }
}

#[test]
fn a_wait_and_no_answer() {
    let busy = Response { status: 429, headers: Headers::new([("Retry-After", "60")]), body: b"{}".to_vec() };
    let (client, site) = rig(false, vec![Ok(busy)]);
    let from = client.now();
    go(&client);
    let Some(Trip::Limited(Some(until))) = client.trips().get("pass") else { panic!("not limited") };
    assert!(until >= from + 60_000. && until <= client.now() + 60_000.);
    assert!(client.travel("pass").is_none());
    assert_eq!(site.asked.lock().unwrap().len(), 1);

    let (client, _) = rig(false, vec![Err("Failed to fetch".into()), Ok(Response { status: 403, body: b"<html>".to_vec(), ..Default::default() })]);
    go(&client);
    assert_eq!(client.trips().get("pass"), Some(Trip::Failed("Failed to fetch".into())));
    go(&client);
    assert_eq!(client.trips().get("pass"), Some(Trip::Failed("Trade site answered 403".into())));
}
