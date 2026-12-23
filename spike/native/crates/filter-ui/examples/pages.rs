//! Draws the loot filter's pages off screen, for both games, from saved
//! prices: `pages <out folder> [only names with this]`. A shot may press and
//! drag first, by where things stood in the shot before.
use gpui::*;
use serde::Deserialize;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use woke_core::{Game, GameData};
use woke_filter_ui::nav::{Gear, Loot, Tab};
use woke_filter_ui::{Disk, Editor, Filter, ItemCard, Market, SIZE};
use woke_loot::Str;
use woke_loot::cats::Kind;
use woke_loot::clusters::NinjaLine;
use woke_loot::compose::Snapshot;
use woke_loot::economy::{Price, Prices2};
use woke_loot::tuning::Game as LootGame;

#[derive(Deserialize)]
struct One { items: Vec<(Str, Str, Str, f64, f64)>, clusters: Vec<NinjaLine> }
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Two { divine_chaos: f64, items: Vec<(Str, Str, Str, f64, f64)> }

/// The prices the goldens are taken with too.
fn prices(public: &Path, poe2: bool) -> Snapshot {
    if poe2 {
        let d: Two = woke_loot::ranks::json(&public.join("data/poe2/day1-prices.json")).unwrap();
        let item: std::collections::HashMap<Str, f64> = d.items.iter().filter(|r| r.2.is_empty()).map(|r| (r.1.clone(), r.3 * d.divine_chaos)).collect();
        let unique = item.iter().map(|(k, v)| (k.clone(), vec![(Str::new(), *v)])).collect();
        return Snapshot { divine: Some(d.divine_chaos), two: Prices2 { item, unique }, ..Default::default() };
    }
    let c: One = serde_json::from_slice(&std::fs::read(public.join("../../testing/fixtures/drops/poe1-prices.json")).unwrap()).unwrap();
    let items = c.items.into_iter().map(|(kind, name, variant, chaos, gaps)| Price { kind, name, variant, chaos, gaps: Some(gaps), ..Price::default() }).collect();
    Snapshot { divine: Some(174.), items, clusters: woke_loot::clusters::read(&c.clusters), ..Default::default() }
}

struct Stage(Option<AnyView>);
impl Render for Stage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement { div().size_full().bg(rgb(0x000000)).p(px(4.)).children(self.0.clone()) }
}

/// What a shot does before its picture.
#[derive(Clone, Copy)]
#[allow(dead_code)]
enum Do { Go(Tab, Loot), OnGear(Gear), Click(f32, f32), Hover(f32, f32), Drag((f32, f32), (f32, f32)), Wheel(f32, f32, f32), Find(&'static str), Key(&'static str), Copy(&'static str) }
use Do::*;
/// (name, steps): each goes on from the one before it.
type Shot = (&'static str, &'static [Do]);
const CURRENCY: Loot = Loot::Priced(Kind::Currency);
const ONE: &[Shot] = &[
    ("currency", &[Go(Tab::Loot, CURRENCY)]),
    ("state-menu", &[Click(60., 142.), Click(700., 338.)]),
    ("look-panel", &[Click(700., 338.), Click(334., 338.), Hover(5., 400.)]),
    ("steps-panel", &[Click(356., 338.), Hover(5., 400.)]),
    ("step", &[Click(356., 338.), Click(480., 215.)]),
    ("drag", &[Click(480., 215.), Drag((525., 236.), (570., 236.))]),
    ("tooltip", &[Hover(290., 389.)]),
    ("card", &[Click(290., 389.), Hover(5., 400.)]),
    ("card-look", &[Click(278., 499.), Hover(5., 400.)]),
    ("card-menu", &[Click(341., 445.)]),
    ("all-loot", &[Click(341., 445.), Click(280., 338.), Click(60., 142.), Hover(5., 400.)]),
    ("profiles", &[Click(60., 142.), Click(906., 20.)]),
    ("unsaved", &[Click(906., 20.), Click(347., 132.)]),
    ("offline", &[Click(838., 742.)]),
    ("search", &[Click(838., 742.), Find("essence of h")]),
    ("empty-page", &[Go(Tab::Loot, Loot::AlwaysOn)]),
];
/// The pages of gear, flasks and levelling, after ONE in both games.
const GEAR: &[Shot] = &[
    ("gear", &[OnGear(Gear::Rares), Hover(5., 400.)]),
    ("ranks", &[OnGear(Gear::Ranks)]),
    ("levelling", &[Go(Tab::Loot, Loot::Levelling)]),
    ("levelling-more", &[Wheel(600., 500., 900.)]),
];
const GEAR1: &[Shot] = &[("flasks", &[OnGear(Gear::Flasks)]), ("tinctures", &[OnGear(Gear::Tinctures)])];
const GEAR2: &[Shot] = &[("charms", &[OnGear(Gear::Charms)]), ("lifemana", &[Go(Tab::Loot, Loot::Flasks)])];

/// The Alt+F card over items as the game copies them.
const RARE1: &str = "Item Class: Body Armours\nRarity: Rare\nVaal Regalia\n--------\nEnergy Shield: 171\n--------\nRequirements:\nLevel: 68\nInt: 194\n--------\nSockets: B-B-B-B-B\n--------\nItem Level: 84\n--------\nUnidentified\n--------\nElder Item\n";
const KNOWN1: &str = "Item Class: Boots\nRarity: Rare\nDoom Stride\nTwo-Toned Boots\n--------\nItem Level: 86\n--------\n{ Prefix Modifier \"Hellion's\" (Tier: 1) — Speed }\n35% increased Movement Speed\n{ Prefix Modifier \"Fecund\" (Tier: 1) — Life }\n+99(90-99) to maximum Life\n{ Suffix Modifier \"of the Magma\" (Tier: 3) — Elemental, Fire, Resistance }\n+34(31-35)% to Fire Resistance\n";
const WHITE1: &str = "Item Class: Body Armours\nRarity: Normal\nPlate Vest\n--------\nArmour: 23\n--------\nSockets: R-R B\n--------\nItem Level: 74\n";
const UNIQUE1: &str = "Item Class: Belts\nRarity: Unique\nHeadhunter\nLeather Belt\n--------\nRequirements:\nLevel: 40\n--------\nItem Level: 80\n--------\n+40(25-40) to maximum Life (implicit)\n--------\n+55(40-55) to Strength\n";
const FLASK1: &str = "Item Class: Utility Flasks\nRarity: Magic\nQuicksilver Flask\n--------\nQuality: +20% (augmented)\nLasts 7.20 (augmented) Seconds\n--------\nRequirements:\nLevel: 4\n--------\nItem Level: 85\n--------\nUnidentified\n";
const CHAOS: &str = "Item Class: Stackable Currency\nRarity: Currency\nChaos Orb\n--------\nStack Size: 5/20\n";
const CARD1: &[Shot] = &[
    ("altf-rare", &[Copy(RARE1), Hover(5., 700.)]), ("altf-drag", &[Drag((150., 195.), (260., 195.)), Hover(5., 700.)]),
    ("altf-white", &[Copy(WHITE1), Hover(5., 700.)]), ("altf-hide", &[Key("5"), Hover(5., 700.)]),
    ("altf-known", &[Copy(KNOWN1), Hover(5., 700.)]), ("altf-try", &[Click(320., 112.), Hover(5., 700.)]),
    ("altf-unique", &[Copy(UNIQUE1), Hover(5., 700.)]), ("altf-chaos", &[Copy(CHAOS), Hover(5., 700.)]), ("altf-flask", &[Copy(FLASK1), Hover(5., 700.)]),
];
const RARE2: &str = "Item Class: Body Armours\nRarity: Rare\nVile Robe\n--------\nEnergy Shield: 160\n--------\nRequirements:\nLevel: 65\nInt: 157\n--------\nItem Level: 81\n--------\nUnidentified\n";
const WHITE2: &str = "Item Class: Boots\nRarity: Normal\nRough Greaves\n--------\nArmour: 14\n--------\nItem Level: 30\n";
const UNIQUE2: &str = "Item Class: Belts\nRarity: Unique\nHeadhunter\nHeavy Belt\n--------\nItem Level: 80\n--------\n+55(40-55) to Strength\n";
const CARD2: &[Shot] = &[("altf-rare", &[Copy(RARE2), Hover(5., 700.)]), ("altf-white", &[Copy(WHITE2), Hover(5., 700.)]), ("altf-unique", &[Copy(UNIQUE2), Hover(5., 700.)]), ("altf-chaos", &[Copy(CHAOS), Hover(5., 700.)])];

fn mouse(w: &mut Window, cx: &mut App, what: Do) {
    let at = |x: f32, y: f32| point(px(x + 4.), px(y + 4.));
    let to = |w: &mut Window, cx: &mut App, p, held| { w.dispatch_event(PlatformInput::MouseMove(MouseMoveEvent { position: p, pressed_button: held, modifiers: Default::default() }), cx); };
    let down = |w: &mut Window, cx: &mut App, p| { w.dispatch_event(PlatformInput::MouseDown(MouseDownEvent { button: MouseButton::Left, position: p, modifiers: Default::default(), click_count: 1, first_mouse: false }), cx); };
    let up = |w: &mut Window, cx: &mut App, p| { w.dispatch_event(PlatformInput::MouseUp(MouseUpEvent { button: MouseButton::Left, position: p, modifiers: Default::default(), click_count: 1 }), cx); };
    match what {
        Hover(x, y) => to(w, cx, at(x, y), None),
        Click(x, y) => { let p = at(x, y); to(w, cx, p, None); w.draw(cx).clear(cx); down(w, cx, p); w.draw(cx).clear(cx); up(w, cx, p) }
        Drag(a, b) => {
            let (a, b) = (at(a.0, a.1), at(b.0, b.1));
            to(w, cx, a, None); w.draw(cx).clear(cx); down(w, cx, a); w.draw(cx).clear(cx);
            to(w, cx, b, Some(MouseButton::Left)); w.draw(cx).clear(cx); up(w, cx, b)
        }
        Wheel(x, y, by) => { w.dispatch_event(ScrollEvent { position: at(x, y), delta: ScrollDelta::Pixels(point(px(0.), px(-by))), ..Default::default() }.to_platform_input(), cx); }
        Key(k) => { w.dispatch_keystroke(Keystroke::parse(k).unwrap(), cx); }
        Go(..) | OnGear(_) | Find(_) | Copy(_) => {}
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (out, only) = (PathBuf::from(&args[1]), args.get(2).cloned().unwrap_or_default());
    std::fs::create_dir_all(&out).unwrap();
    let public = PathBuf::from(std::env::var_os("WOKE_NATIVE_DATA").expect("WOKE_NATIVE_DATA"));
    let assets = PathBuf::from(std::env::var_os("WOKE_NATIVE_ASSETS").expect("WOKE_NATIVE_ASSETS"));
    let kept = std::env::temp_dir().join(format!("woke-loot-pages-{}", std::process::id()));
    let icons = public.join("../../testing/fixtures/icons");
    woke_ui::art::set_fetch(move |url| std::fs::read(icons.join(url.split_once("poecdn.com/")?.1)).ok());
    woke_panel::item_tip::set_data_root(public.clone());
    gpui_platform::application().run(move |cx| {
        woke_ui::init(assets.as_ref(), cx);
        let full = size(px(SIZE.0 + 8.), px(SIZE.1 + 8.));
        let opening = cx.open_window(WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds(point(px(0.), px(0.)), full))),
            titlebar: None, focus: false, show: false, kind: WindowKind::PopUp, ..Default::default()
        }, |_, cx| cx.new(|_| Stage(None)));
        cx.spawn(async move |cx| {
            let win = opening.await.unwrap();
            // Drawing needs the view free, so by the window alone from here.
            let stage = win.update(cx, |_, _, cx| cx.entity()).unwrap();
            let win: AnyWindowHandle = win.into();
            for (poe2, own) in [(false, (GEAR1, CARD1)), (true, (GEAR2, CARD2))] {
                let (core, game, tag) = if poe2 { (Game::Poe2, LootGame::Poe2, "p2") } else { (Game::Poe1, LootGame::Poe1, "p1") };
                let data = GameData::load(&public, core).ok().map(Arc::new);
                let market = Market { prices: Some(Arc::new(prices(&public, poe2))), league: "Standard".into(), at: Some(1.7e12), start: None };
                let public = public.clone();
                let disk = Disk::new(&kept, game);
                let read = data.clone();
                let (editor, card) = win.update(cx, |_, w, cx| {
                    w.resize(full);
                    let filter = Filter::open(public, disk, game, data, market, cx);
                    let card = cx.new(|cx| ItemCard::new(filter.clone(), None, cx));
                    let e = cx.new(|cx| Editor::new(filter, None, w, cx));
                    stage.update(cx, |st, cx| { st.0 = Some(e.clone().into()); cx.notify() });
                    (e, card)
                }).unwrap();
                let settled = async |cx: &mut AsyncApp| for _ in 0..3000 {
                    let done = cx.update(|cx| { let f = editor.read(cx).filter().read(cx); if let Some(e) = &f.error { println!("{tag}: {e}") } f.error.is_some() || (f.built.is_some() && !f.building) });
                    if done { break }
                    cx.background_executor().timer(Duration::from_millis(20)).await;
                };
                settled(cx).await;
                for (name, steps) in ONE.iter().chain(GEAR).chain(own.0).chain(own.1).filter(|s| s.0.contains(&only)) {
                    for s in *steps {
                        win.update(cx, |_, w, cx| {
                            w.draw(cx).clear(cx);
                            match *s {
                                Go(tab, page) => editor.read(cx).nav().clone().update(cx, |n, cx| { n.search("".into(), cx); if tab == Tab::Loot { n.pick(page, cx) } else { n.pick_tab(tab, cx) } }),
                                OnGear(g) => editor.read(cx).nav().clone().update(cx, |n, cx| { n.pick_tab(Tab::Gear, cx); n.pick_gear(g, cx) }),
                                Find(q) => editor.read(cx).nav().clone().update(cx, |n, cx| n.search(q.into(), cx)),
                                Copy(t) => {
                                    let parsed = read.as_ref().and_then(|d| woke_core::parse(d, t).ok()).map(Arc::new);
                                    card.update(cx, |c, cx| c.show(t.into(), parsed, cx));
                                    stage.update(cx, |st, cx| { st.0 = Some(card.clone().into()); cx.notify() });
                                    w.focus(&card.focus_handle(cx), cx);
                                }
                                s => mouse(w, cx, s),
                            }
                        }).unwrap();
                        cx.background_executor().timer(Duration::from_millis(60)).await;
                    }
                    settled(cx).await;
                    // Hints show after a rest; places are known a draw later.
                    for wait in [60, 700, 60] {
                        cx.background_executor().timer(Duration::from_millis(wait)).await;
                        win.update(cx, |_, w, cx| { w.refresh(); w.draw(cx).clear(cx) }).unwrap();
                    }
                    let img = win.update(cx, |_, w, _| w.render_to_image()).unwrap().unwrap();
                    let file = out.join(format!("{tag}-{name}.png"));
                    img.save(&file).unwrap();
                    println!("{} {}x{}", file.display(), img.width(), img.height());
                }
            }
            let _ = std::fs::remove_dir_all(&kept);
            cx.update(|cx| cx.quit());
        }).detach();
    });
}
