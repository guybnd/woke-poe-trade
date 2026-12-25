//! The build in use, over the game: its icon, menu and card (WidgetPobBuilds.vue's
//! DockItem and BuildHoverCard.vue).
use super::bits::dots;
use super::gems::{colours, full_name};
use super::*;
use crate::feature::leaf;
use gpui::{ElementId, FontWeight, Stateful};
use woke_dock::play::look::{Choice, Look};
use woke_dock::play::{Id, Ink, Tool, World};
use woke_on_tree::feature::{DRAWN, Do as Draw, Else, OnTree, Which};
use woke_pob::gems::{live_gems, main_group};
use woke_pob::model::{ordered, short, stat_line};
use woke_pob::parse::Group;
use woke_ui::parts::item::tipped;

const ID: Id = "pob-builds";
/// So many of its links.
const LINKS: usize = 3;

pub struct BuildIcon { of: Handle<Builds>, tree: Handle<OnTree>, /** The last note it put up. */ told: Option<u32> }
impl BuildIcon {
    pub fn new(of: Handle<Builds>, tree: Handle<OnTree>) -> BuildIcon {
        // What came before isn't told again.
        let told = of.state().and_then(|s| s.note.as_ref().map(|n| n.n));
        BuildIcon { of, tree, told }
    }
    /// While a build of this game is in use.
    fn state(&self, w: &World) -> Option<Arc<Shown>> { self.of.state().filter(|s| s.poe2 == w.poe2() && s.in_use.is_some()) }
    fn drawn(&self) -> bool { self.tree.state().is_some_and(|t| t.on == Some(Which::Build)) }
}
/// The key that draws it; none: switched off.
fn key(s: &Shown) -> Option<String> { s.tool.get("treeHotkey").map_or(Some("Alt + T".into()), |k| k.as_str().map(Into::into)) }
/// The main link, then the biggest others.
pub fn links(groups: &[Group]) -> Vec<&Group> {
    let main = main_group(groups);
    let mut rest: Vec<&Group> = groups.iter().filter(|g| main.is_none_or(|m| !std::ptr::eq(m, *g)) && g.enabled && live_gems(g).count() >= 2).collect();
    rest.sort_by_key(|g| std::cmp::Reverse(live_gems(g).count()));
    main.into_iter().chain(rest).take(LINKS).collect()
}
/// PoB runs a god's words together: "TheBrineKing".
fn god(id: &str) -> String {
    let mut out = String::new();
    for c in id.chars() {
        if c.is_ascii_uppercase() && out.ends_with(|l: char| l.is_ascii_lowercase()) { out.push(' ') }
        out.push(c)
    }
    out
}

impl Tool for BuildIcon {
    fn id(&self) -> Id { ID }
    fn look(&self, w: &World) -> Look {
        let Some(s) = self.state(w) else { return Look::of(w.facts, ID, "PoB builds", false) };
        let name = s.in_use.as_ref().map(|o| leaf(&o.rel)).filter(|n| !n.is_empty()).unwrap_or("PoB builds");
        // PoE 2's tree isn't read off the screen yet.
        let menu = if s.poe2 { vec![] } else { vec![Choice::new(format!("Draw on the game's tree{}", key(&s).map(|k| format!(" ({k})")).unwrap_or_default()), "fas fa-diagram-project", "tree").checked(self.drawn())] };
        Look { wm_id: Some(w.window(KIND)), game_click: s.tool["treeOnIconClick"] != false, card_width: 384., menu, ..Look::of(w.facts, ID, name, true) }
    }
    fn card(&self, w: &World, ink: &Ink) -> AnyElement {
        let Some(s) = self.state(w) else { return div().into_any_element() };
        let Some(o) = &s.in_use else { return div().into_any_element() };
        let small = || div().body(ink.px(11.5)).text_color(DIM);
        let head = |t: String| div().pt(ink.px(7.)).label(ink.px(13.)).spaced(0.08).text_color(FAINT).child(t);
        let l = o.loadout();
        let set = l.skills.as_ref().map(|p| p.item);
        let class = [&o.d.summary.ascend_class_name, &o.d.summary.class_name].into_iter().find(|c| !c.is_empty()).cloned().unwrap_or_default();
        let all = set.map_or(vec![], |x| links(&x.groups));
        let mut d = ink.col(0.).px(ink.px(PAD)).pt(ink.px(6.)).pb(ink.px(8.)).text_size(ink.px(13.)).line_height(ink.px(20.))
            .child(small().placed("who").flex().min_w_0().child(div().flex_none().child(format!("{class}{}", s.me.level.map(|l| format!(" · Level {l}")).unwrap_or_default())))
                .children(set.map(|x| div().flex().min_w_0().child(div().flex_none().whitespace_nowrap().child("\u{a0}· ")).child(div().min_w_0().truncate().text_color(ACCENT).child(x.title.clone())))));
        if !all.is_empty() { d = d.child(head(if s.poe2 { "Your skills" } else { "Your links" }.into())) }
        for (i, g) in all.iter().enumerate() {
            let gems = ordered(g).enumerate().flat_map(|(j, x)| {
                let name = x.name.strip_suffix(" Support").unwrap_or(&x.name).to_string();
                [(j > 0).then(|| div().flex_none().text_color(GEM).child("\u{a0}·\u{a0}").into_any_element()), Some(gem(("link", i * 100 + j), &x.name, name, s.poe2).into_any_element())]
            }).flatten();
            d = d.child(ink.row(6.).min_w_0().items_start().children((!s.poe2).then(|| div().flex_none().pt(ink.px(6.)).child(dots(("dots", i), &colours(g, &s))))).child(div().flex().flex_1().flex_wrap().min_w_0().children(gems)));
        }
        if !s.poe2 {
            let on = self.drawn();
            d = d.child(ink.button("draw", "tree", "").w_full().mt(ink.px(6.)).child(ink.sign("fa-diagram-project", 11.)).child(if on { "Hide build on passive tree" } else { "Draw build on passive tree" })
                .children((!woke_ui::tips::gone(DRAWN)).then(|| div().placed("new").flex_none().px(ink.px(4.)).rounded(px(2.)).bg(ACCENT).text_color(gpui::black()).text_size(ink.px(11.)).font_weight(FontWeight::SEMIBOLD).child("New")))
                .children(key(&s).map(|k| ink.keys(&k).ml_auto())));
        }
        if let Some((title, diff)) = &o.next.tree {
            d = d.child(head("Next".into())).child(ink.row(8.).min_w_0().placed("next").child(div().min_w_0().truncate().child(title.clone()))
                .children(diff.as_ref().map(|x| small().ml_auto().flex().flex_none().gap(ink.px(3.)).child(div().text_color(UP).child(format!("+{}", x.added))).child(if x.added == 1 { "point" } else { "points" }))));
        }
        let gods: Vec<String> = [&o.d.pantheon_major, &o.d.pantheon_minor].into_iter().filter(|g| !g.is_empty()).map(|g| god(g)).collect();
        if !gods.is_empty() { d = d.child(head("Pantheon".into())).child(div().placed("pantheon").child(gods.join(" + "))) }
        let st = &o.d.summary.stats;
        let more = |k: &str, least: f64, of: &str| st.get(k).filter(|n| *n > least).map(|n| format!("{} {of}", short(n))).unwrap_or_default();
        let saved = [stat_line(st), more("Life", 1., "life"), more("EnergyShield", 0., "ES")].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join(" · ");
        if !saved.is_empty() {
            d = d.child(head(format!("Saved in PoB{}", if o.d.stats_set.is_empty() { String::new() } else { format!(" · {}", o.d.stats_set) }))).child(small().placed("saved").child(saved));
        }
        d.into_any_element()
    }
    fn act(&mut self, act: &str, arg: &str, w: &mut World) {
        match act {
            // A card or menu over the tree would be in the picture of it.
            "tree" => { w.shut(ID); self.tree.act(Draw::Toggle(Which::Build, Else::Say)) }
            "game-click" => { w.shut(ID); self.tree.act(Draw::Toggle(Which::Build, Else::Open)) }
            "undo" => if let Ok(n) = arg.parse() { self.of.act(Do::Undo(n)) },
            _ => {}
        }
    }
    fn changed(&mut self, w: &mut World) {
        let Some(s) = self.of.state().filter(|s| s.poe2 == w.poe2()) else { return };
        // Your character brought its build: said over the game, where you are.
        let Some(n) = s.note.as_ref().filter(|n| n.over_game && self.told != Some(n.n)) else { return };
        self.told = Some(n.n);
        let undo = n.n.to_string();
        w.note(ID, &n.text, n.undo.then_some(("undo", &*undo)));
    }
}
fn gem(id: impl Into<ElementId>, name: &str, shown: String, poe2: bool) -> Stateful<gpui::Div> {
    let text = shown.clone();
    tipped(div().placed(id).text_color(GEM).child(shown).children(word(move || text.clone())), Named::new(full_name(name, poe2)).kind(Some("SkillGem")))
}
