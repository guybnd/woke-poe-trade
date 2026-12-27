//! The parts on a Windows PC: its encryption, the WebView2 window, WinHTTP.
use crate::{Cipher, Disk, Event, Heard, Open, Parts, Seen, Signin, Times, Window};
use std::path::PathBuf;
use std::sync::Arc;
use woke_net::client::user_agent;
use woke_net::cookies::SESSION;
use woke_net::http::WinHttp;
use woke_net::saved::Saved;
use woke_web::{Browser, Options, Place, vault};

pub const CIPHER: Cipher = Cipher { save: vault::save, load: vault::load, forget: vault::forget, wipe: woke_web::forget, has_asides: |p| !woke_web::asides(p).is_empty(), clear_asides: woke_web::clear_asides };

impl Window for Browser {
    fn focus(&self) { Browser::focus(self) }
    fn close(&self) { Browser::close(self) }
}

/// Where the window signs in.
pub struct Page { /** "https://www.pathofexile.com". */ pub site: String, pub data: PathBuf }
impl Page {
    pub fn opener(self) -> Open {
        Box::new(move |mut heard: Heard| {
            let options = Options {
                title: "Sign in to pathofexile.com".into(), url: format!("{}/login", self.site), place: Place::Middle { w: 520, h: 760 },
                // Steam's sign-in wants a window: it gets this one.
                data: self.data.clone(), new_windows_here: true, login: Some((self.site.clone(), SESSION.into())), own: None,
            };
            let browser = Browser::open(options, move |e| heard(match e {
                woke_web::Event::Opened { window } => Seen::Opened(window),
                woke_web::Event::Login(value) => Seen::Login(value),
                woke_web::Event::Account => Seen::Account,
                woke_web::Event::Failed(why) => Seen::Failed(why),
                woke_web::Event::Closed { .. } => Seen::Closed,
                woke_web::Event::Started { .. } | woke_web::Event::Uneasy(_) | woke_web::Event::Escape | woke_web::Event::Lean | woke_web::Event::Ending | woke_web::Event::Said(_) | woke_web::Event::Link(_) => return,
            }))?;
            Ok(Box::new(browser) as Box<dyn Window>)
        })
    }
}

/// The app's: `kept` is its own data folder as it resolved it (`paths::kept()`).
/// One for the whole run, whichever game is up.
pub fn pc(kept: PathBuf, hear: impl Fn(Event) + Send + Sync + 'static) -> Result<Signin, String> {
    let disk = Disk::new(kept, CIPHER);
    let open = Page { site: format!("https://{}", crate::ask::HOST), data: disk.browser() }.opener();
    let crate::start::Web { main, probe, open } = crate::start::web(Saved::wanted(), || Ok(Arc::new(WinHttp::new(&user_agent())?)), open)?;
    let me = Signin::new(Parts { disk, open, main, probe, times: Times::default(), hear: Box::new(hear) });
    // `WOKE_SAVED_ACCOUNT=Name#0001`, heard only where every answer is a saved one.
    Ok(match std::env::var("WOKE_SAVED_ACCOUNT") { Ok(name) if Saved::wanted().is_some() && !name.is_empty() => me.made_up(&name), _ => me })
}
