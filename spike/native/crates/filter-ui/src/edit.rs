//! What the Loot pages write to the settings (currency-edit.ts, row-pin.ts, and
//! CurrencyTab.vue's own): a value back at its default leaves no entry.
use woke_loot::cats::{Cat, Kind, Mode, kind_of_key};
use woke_loot::currency::{Currency, Edits, Eff, ItemEdit, Typed, Unit, poe2, slot_mult};
use woke_loot::style::{Colour, Icon, Patch};
use woke_loot::tuning::Game;
use indexmap::IndexMap;
use woke_loot::{Ctx, Str, js};

pub fn set_mode(c: &mut Currency, cat: Cat, mode: Mode) {
    c.cat_mode.shift_remove(cat.as_str());
    if mode != cat.mode() { c.cat_mode.insert(cat.as_str().into(), mode.as_str().into()); }
}
pub fn set_bias(c: &mut Currency, cat: Cat, pct: f64) {
    c.bias.shift_remove(cat.as_str());
    if pct != 100. { c.bias.insert(cat.as_str().into(), pct); }
}
pub fn bias(c: &Currency, cat: Cat) -> f64 { c.bias.get(cat.as_str()).copied().unwrap_or(100.) }
/// None: follows the list above again. An empty one is every step on.
pub fn set_off(c: &mut Currency, key: &str, list: Option<Vec<u8>>) {
    c.off_by.shift_remove(key);
    if let Some(l) = list { c.off_by.insert(key.into(), l); }
}
pub fn set_ruler(c: &mut Currency, key: &str, starts: Option<[f64; 5]>) {
    c.rulers.shift_remove(key);
    if let Some(s) = starts { c.rulers.insert(key.into(), s); }
    c.drop_old_units();
}
/// A section's look: the patch goes on top of the one it has.
pub fn patch_look(c: &mut Currency, cat: Cat, p: Option<&Patch>) {
    let was = c.cats.shift_remove(cat.as_str()).unwrap_or_default();
    if let Some(p) = p { c.cats.insert(cat.as_str().into(), was.under(p)); }
}
/// Styles saved from the old Chase uniques and Special maps menus count as part
/// of the section's look: they keep working until the section is reset. The
/// maps style is one for every special map.
fn old_style(c: &mut Currency, cat: Cat) -> Option<&mut Option<Str>> {
    if cat == Cat::Uniqchase { Some(&mut c.chase_look) } else if cat.kind() == Kind::Maps && cat != Cat::Mapnormal { Some(&mut c.map_look) } else { None }
}
pub fn look_set(c: &Currency, cat: Cat) -> bool {
    c.cats.contains_key(cat.as_str()) || if cat == Cat::Uniqchase { c.chase_look.is_some() } else { cat.kind() == Kind::Maps && cat != Cat::Mapnormal && c.map_look.is_some() }
}
pub fn reset_look(c: &mut Currency, cat: Cat) {
    patch_look(c, cat, None);
    if let Some(old) = old_style(c, cat) { *old = None }
}
/// What a reset goes back to, for its hover.
pub fn look_back_to(c: &Currency, cat: Cat) -> &'static str {
    if cat.kind() == Kind::Maps && cat != Cat::Mapnormal && c.map_look.is_some() { "its own colours, and every special map to the tinted card" } else { "its own colours" }
}
/// What a section's colour and icon are, on the look it draws at a step.
pub fn section_look(c: &Currency, cat: Cat, drawn: Patch) -> Patch {
    let own = woke_loot::look::cat_colour(cat, c);
    let bare = c.cats.get(cat.as_str()).is_some_and(|p| p.icon == Some(None));
    Patch { text: Some(Colour::new(own.rgb, 255.)), icon: Some((!bare).then_some(Icon { size: 1., color: own.color, shape: own.shape })), ..drawn }
}
/// A step's look for every section: how loud it is, never its colours.
pub fn set_step_look(c: &mut Currency, step: u8, p: Option<&Patch>) {
    let at = &mut c.steps[step as usize];
    *at = match p {
        Some(p) => std::mem::take(at).under(&Patch { font_size: p.font_size, sound: p.sound.clone(), effect: p.effect.clone(), icon: p.icon.clone(), ..Patch::default() }),
        None => Patch::default(),
    };
}

// ---- items ----

pub fn set_item(items: &mut Edits, name: &str, e: Option<ItemEdit>) {
    items.shift_remove(name);
    if let Some(e) = e.filter(|e| *e != ItemEdit::default()) { items.insert(name.into(), e); }
}
/// The mode of every one of these; their other edits stay.
pub fn set_items_mode(items: &mut Edits, names: &[Str], mode: Mode) {
    for n in names {
        let mut e = items.get(n).cloned().unwrap_or_default();
        e.step = None;
        if e.supply == Some(1.) { e.supply = None }
        match mode {
            Mode::Off => e.step = Some(0),
            Mode::Always => e.supply = Some(1.),
            Mode::Auto => {}
        }
        if e == ItemEdit::default() { items.shift_remove(n); } else { items.insert(n.clone(), e); }
    }
}

/// A row's one state: its price decides, hidden by you, or pinned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State { Price, Hidden, Always }
impl State {
    pub fn words(self) -> &'static str {
        match self { State::Price => "the price decides", State::Hidden => "hidden by you", State::Always => "always shows (pinned)" }
    }
}
pub fn pinned(e: Option<&ItemEdit>) -> bool { e.is_some_and(|e| e.supply == Some(1.) && e.step != Some(0)) }
pub fn state(e: Option<&ItemEdit>) -> State {
    if e.is_some_and(|e| e.step == Some(0)) { State::Hidden } else if pinned(e) { State::Always } else { State::Price }
}
pub fn next_state(s: State, pinnable: bool) -> State {
    match s { State::Price => State::Hidden, State::Hidden if pinnable => State::Always, _ => State::Price }
}
pub fn pin(e: Option<&ItemEdit>) -> ItemEdit {
    let was = pinned(e);
    let mut out = e.cloned().unwrap_or_default();
    if out.step == Some(0) { out.step = None }
    out.supply = (!was).then_some(1.);
    out
}
fn tick(e: Option<&ItemEdit>) -> ItemEdit {
    let mut out = e.cloned().unwrap_or_default();
    if out.step == Some(0) { out.step = None; return out }
    if out.supply == Some(1.) { out.supply = None }
    out.step = Some(0);
    out
}
/// Price, hidden, always, price.
pub fn cycle(e: Option<&ItemEdit>, can_pin: bool) -> ItemEdit {
    match state(e) {
        State::Price => tick(e),
        State::Hidden => if can_pin { pin(e) } else { tick(e) },
        State::Always => pin(e),
    }
}

/// What an item's own card can say: the three of a section, or a set step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Show { Auto, Off, Always, At(u8) }
/// None: it has no say of its own, so its section's stands.
pub fn own_show(e: &ItemEdit) -> Option<Show> {
    match (e.step, e.supply) {
        (Some(0), _) => Some(Show::Off),
        (Some(s), _) => Some(Show::At(s)),
        (None, Some(1.)) => Some(Show::Always),
        _ if e.priced => Some(Show::Auto),
        _ => None,
    }
}
/// `section`: its section's mode; "by price" is only said aloud against another.
pub fn set_show(e: &mut ItemEdit, to: Show, section: Mode) {
    if e.supply == Some(1.) { e.supply = None }
    (e.step, e.priced) = (None, false);
    match to {
        Show::Auto => e.priced = section != Mode::Auto,
        Show::Off => e.step = Some(0),
        Show::Always => e.supply = Some(1.),
        Show::At(s) => e.step = Some(s),
    }
}
/// The sizes a stack floor can be: always shown from that many.
pub fn floors(full: f64) -> Vec<f64> {
    let mut out: Vec<f64> = [2., 3., 5., 10., 20., 50., 100., 200., 500., 1000., 5000.].into_iter().filter(|n| *n < full).collect();
    if full > 1. { out.push(full) }
    out
}

// ---- steps and rulers ----

/// Whose steps a ruler sets: every page's, a page's or a section's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Scope { All, Page(Kind), Section(Cat), Gold }
impl Scope {
    pub fn key(self) -> &'static str {
        match self { Scope::All => "all", Scope::Page(k) => k.as_str(), Scope::Section(c) => c.as_str(), Scope::Gold => "gold" }
    }
    fn cat(self) -> Option<Cat> {
        match self { Scope::Section(c) => Some(c), Scope::Gold => Some(Cat::Gold), _ => None }
    }
}
fn is_page(key: &str) -> bool { Kind::parse(key).is_some() }

/// The steps off for a scope.
pub fn off_in(c: &Currency, s: Scope) -> Vec<u8> {
    let o = &c.off_by;
    let all = || o.get("all").cloned().unwrap_or_default();
    match s {
        Scope::All => all(),
        Scope::Page(k) => o.get(k.as_str()).cloned().unwrap_or_else(all),
        _ => {
            let cat = s.cat().unwrap_or(Cat::Gold);
            o.get(cat.as_str()).or_else(|| o.get(cat.kind().as_str())).cloned().unwrap_or_else(all)
        }
    }
}
/// A step on or off on All loot or a page goes to everything under it that has
/// steps of its own; a list left like the one above follows it again.
pub fn step_down(c: &mut Currency, key: &str, step: u8, off: bool) {
    let next = &mut c.off_by;
    if !next.contains_key(key) {
        let from = match key {
            "all" => vec![],
            k if is_page(k) => next.get("all").cloned().unwrap_or_default(),
            k => next.get(kind_of_key(k).as_str()).or_else(|| next.get("all")).cloned().unwrap_or_default(),
        };
        next.insert(key.into(), from);
    }
    let under = |k: &str| k == key || key == "all" || (is_page(key) && k != "all" && !is_page(k) && kind_of_key(k).as_str() == key);
    for (_, list) in next.iter_mut().filter(|(k, _)| under(k)) {
        list.retain(|x| *x != step);
        if off { list.push(step) }
        list.sort();
    }
    let was = next.clone();
    next.retain(|k, v| {
        let page = if is_page(k) { None } else { was.get(kind_of_key(k).as_str()) };
        k == "all" || !under(k) || Some(&*v) != page.or_else(|| was.get("all"))
    });
}
pub fn toggle_step(c: &mut Currency, s: Scope, step: u8) {
    let now = off_in(c, s);
    let off = !now.contains(&step);
    match s {
        Scope::All | Scope::Page(_) => step_down(c, s.key(), step, off),
        _ => {
            let mut list = now;
            list.retain(|x| *x != step);
            if off { list.push(step) }
            list.sort();
            let above = if s == Scope::Gold || s.cat() == Some(Cat::Gold) { Scope::All } else { Scope::Page(s.cat().unwrap_or(Cat::Orbs).kind()) };
            let same = list == off_in(c, above);
            set_off(c, s.key(), (!same).then_some(list));
        }
    }
}

/// The ruler that counts for a scope, its own first.
fn ruler_of(rulers: &IndexMap<Str, [f64; 5]>, s: Scope) -> Option<[f64; 5]> {
    match s {
        Scope::All | Scope::Gold => None,
        Scope::Page(k) => rulers.get(k.as_str()),
        Scope::Section(c) => rulers.get(c.as_str()).or_else(|| rulers.get(c.kind().as_str())),
    }.copied()
}
fn bias_mult(c: &Currency, s: Scope) -> f64 { s.cat().map_or(1., |cat| 100. / bias(c, cat)) }
/// Each step's own price, before the first one holds the others up.
fn raw(line: f64, from: [f64; 4], ruler: Option<[f64; 5]>, k: f64) -> [f64; 5] {
    ruler.unwrap_or([line * k, from[0] * k, from[1] * k, from[2] * k, from[3] * k])
}
fn held(r: [f64; 5]) -> [f64; 5] { r.map(|v| v.max(r[0])) }

/// One ruler, worked out: what it shows after Strictness and what each step does.
#[derive(Debug, Clone, PartialEq)]
pub struct Ruler {
    pub scope: Scope,
    pub shown: [f64; 5],
    /// Each step's own price: a step under the line is squeezed out.
    pub nominal: [f64; 5],
    /// Without your change here.
    pub built_in: [f64; 5],
    pub off: Vec<u8>,
    /// On because you lowered this ruler's line to it, by step.
    pub by_you: [bool; 6],
    pub gold_squeezed: bool,
    pub gold_small: bool,
}
impl Ruler {
    pub fn new(eff: &Eff, scope: Scope) -> Ruler {
        let c = eff.c;
        let k = bias_mult(c, scope);
        let own = raw(eff.line, eff.from, ruler_of(&eff.rulers, scope), k);
        let gold = scope == Scope::Gold;
        let own = if gold { eff.gold } else { own };
        let shown = if gold { own } else { held(own) };
        let mult = if c.line > 0. { eff.line / c.line } else { 1. };
        let on_page = matches!(scope, Scope::Section(s) if !c.rulers.contains_key(s.as_str()) && c.rulers.contains_key(s.kind().as_str()));
        let d = Currency::defaults(eff.cx.game);
        let strict = if gold || on_page { shown[0] } else { d.line * mult * k };
        let mut nominal = own;
        if !gold { nominal[0] = own[0].min(strict / mult) }
        let mut by_you = [false; 6];
        for s in 1..5 {
            by_you[s] = !gold && shown[0] < strict - 1e-9 && own[s] <= strict + 1e-9 && shown[s] > shown[s - 1] + 1e-9;
        }
        let built_in = match scope {
            Scope::Gold => shown,
            Scope::All => {
                let plain = Currency { line: d.line, from: d.from, rulers: IndexMap::new(), ..c.clone() };
                let e = Eff::new(eff.cx, &plain, eff.items, eff.base_level, eff.start);
                held(raw(e.line, e.from, None, 1.))
            }
            Scope::Page(_) => held(raw(eff.line, eff.from, None, 1.)),
            Scope::Section(s) => held(raw(eff.line, eff.from, eff.rulers.get(s.kind().as_str()).copied(), k)),
        };
        let squeezes = gold && eff.level as f64 >= eff.cx.tuning.gold_small_off_from;
        Ruler { scope, shown, nominal, built_in, off: off_in(c, scope), by_you, gold_squeezed: squeezes, gold_small: c.gold_small == Some(true) }
    }
    pub fn is_gold(&self) -> bool { self.scope == Scope::Gold }
}

/// The unit a price is read in, and what one costs in chaos; None for chaos.
pub type In = Option<(Unit, f64)>;
/// What is kept for a price read in exalts or divines: as many of them, whatever they cost later.
pub fn typed(chaos: f64, unit: In, lo: f64, hi: f64) -> (f64, Option<Typed>) {
    let Some((unit, per)) = unit else { return (js::precision(chaos, 3).clamp(lo, hi), None) };
    let n = js::precision(chaos / per, 9);
    let v = (n * per).clamp(lo, hi);
    (v, Some(Typed { unit, n: if v == n * per { n } else { v / per }, chaos: v }))
}
/// Your own price for an item.
pub fn set_price(e: &mut ItemEdit, chaos: f64, unit: In) {
    (e.price, e.price_in) = match typed(chaos, unit, 0.0001, 1e7) { (v, Some(t)) => (Some(v), Some(t)), _ => (Some(chaos), None) };
}
/// A handle let go at `shown` (a price after Strictness): kept as before it. `today`: `c` at today's
/// rates, which says what it pushes along. What it doesn't touch stays as it was kept.
#[allow(clippy::too_many_arguments)]
pub fn set_start(c: &mut Currency, today: &Currency, cx: &Ctx, level: usize, gold_mult: f64, scope: Scope, i: usize, shown: f64, unit: In) {
    if scope == Scope::Gold {
        let i = if i == 0 && c.gold_small.is_none() && level as f64 >= cx.tuning.gold_small_off_from { 1 } else { i };
        c.gold[i] = js::round(shown / gold_mult).max(1.);
        return in_order(&mut c.gold, i);
    }
    let all = scope == Scope::All;
    let mult = match i {
        0 if cx.game == Game::Poe2 && !all && kind_of_key(scope.key()) == Kind::Currency => poe2::CURRENCY_STRICT[level],
        0 => slot_mult(cx, level),
        _ => 1.,
    };
    // Back to the price it has without your change here: with that one's unit.
    let above = above(c, scope).1[i];
    let back = above.zip(unit).filter(|(t, (u, per))| t.unit == *u && (t.n * per * mult - shown).abs() < shown * 1e-6).map(|(t, _)| (t.chaos, Some(t)));
    let (at, t) = back.unwrap_or_else(|| typed(shown / mult, unit, 0.01, if all && i == 0 { 10. } else { 1e6 }));
    let starts = |c: &Currency| if all { raw(c.line, c.from, None, 1.) } else { own_starts(c, scope) };
    let was = starts(today);
    let (mut next, mut kept, mut units) = (was, starts(c), own_units(c, scope));
    // All Loot's line goes its own way.
    let from = usize::from(all && i > 0);
    if !(all && i == 0) {
        next[i] = shown / mult;
        in_order(&mut next[from..], i - from);
    }
    for j in 0..5 {
        if j == i || next[j] != was[j] { (kept[j], units[j]) = (at, t) }
    }
    c.starts_in.insert(scope.key().into(), units);
    if all {
        c.line = kept[0];
        c.from = [kept[1], kept[2], kept[3], kept[4]];
        c.drop_old_units();
    } else {
        set_ruler(c, scope.key(), Some(kept));
    }
}
/// The unit a start has without a ruler of its own.
pub fn above_unit(c: &Currency, scope: Scope, i: usize) -> Option<Unit> { above(c, scope).1[i].map(|t| t.unit) }
/// A scope's starts and their units without a ruler of its own.
fn above(c: &Currency, scope: Scope) -> ([f64; 5], [Option<Typed>; 5]) {
    if scope == Scope::All { return (Default::default(), Default::default()) }
    let mut c = c.clone();
    set_ruler(&mut c, scope.key(), None);
    (own_starts(&c, scope), own_units(&c, scope))
}
/// The units of `own_starts`.
fn own_units(c: &Currency, scope: Scope) -> [Option<Typed>; 5] {
    let at = |k: &str| c.starts_in.get(k).copied().unwrap_or_default();
    let key = match scope {
        Scope::All | Scope::Gold => "all",
        Scope::Page(k) => k.as_str(),
        Scope::Section(s) => if c.rulers.contains_key(s.as_str()) { s.as_str() } else { s.kind().as_str() },
    };
    let k = bias_mult(c, scope);
    let units = if c.rulers.contains_key(key) { at(key) } else { at("all").map(|t| t.map(|t| Typed { n: t.n * k, chaos: t.chaos * k, ..t })) };
    if scope == Scope::All { return units }
    let own = raw(c.line, c.from, ruler_of(&c.rulers, scope), k);
    std::array::from_fn(|i| if own[i] < own[0] { units[0] } else { units[i] })
}
/// A scope's starts before Strictness.
fn own_starts(c: &Currency, scope: Scope) -> [f64; 5] { held(raw(c.line, c.from, ruler_of(&c.rulers, scope), bias_mult(c, scope))) }
fn in_order(v: &mut [f64], i: usize) {
    let at = v[i];
    v[i + 1..].iter_mut().for_each(|x| *x = x.max(at));
    v[..i].iter_mut().for_each(|x| *x = x.min(at));
}

/// The ruler's line back where Strictness puts it.
pub fn back_to_strictness(c: &mut Currency, game: Game, scope: Scope) {
    let line = Currency::defaults(game).line;
    let Some(r) = c.rulers.get(scope.key()).copied().filter(|_| scope != Scope::All) else {
        if scope == Scope::All { c.line = line; c.drop_old_units() }
        return;
    };
    let above = match scope { Scope::Section(s) => c.rulers.get(s.kind().as_str()).copied(), _ => None };
    let plain = held(raw(line, c.from, above, bias_mult(c, scope)));
    let next = [plain[0], r[1].max(plain[0]), r[2].max(plain[0]), r[3].max(plain[0]), r[4].max(plain[0])];
    let same = next.iter().zip(plain).all(|(a, b)| (a - b).abs() < 1e-9);
    // The line is the page's again, with its unit; so is a step it holds up.
    let line = if above.is_some() { self::above(c, scope).1[0] } else { None };
    let own = c.starts_in.get(scope.key()).copied().unwrap_or_default();
    c.starts_in.insert(scope.key().into(), std::array::from_fn(|i| if i == 0 || r[i] < plain[0] { line } else { own[i] }));
    set_ruler(c, scope.key(), (!same).then_some(next));
}

/// What you did on a ruler or in its step popover.
#[derive(Debug, Clone, PartialEq)]
pub enum Do {
    /// A handle let go at a price, after Strictness.
    Start(usize, f64),
    Toggle(u8),
    /// The line back where Strictness puts it.
    Strictness,
    GoldSmall(bool),
    /// A step's loudness for every section; None: as built in.
    StepLook(u8, Option<Patch>),
    Bias(f64),
    Faint(bool),
    FaintUntil(f64),
}
/// `level`: the Strictness shown; `gold_mult`: what it does to Gold's sizes; `unit`: what a start is read in.
#[allow(clippy::too_many_arguments)]
pub fn ruler_do(c: &mut Currency, today: &Currency, cx: &Ctx, level: usize, gold_mult: f64, scope: Scope, what: Do, unit: In) {
    match what {
        Do::Start(i, v) => set_start(c, today, cx, level, gold_mult, scope, i, v, unit),
        Do::Toggle(s) => toggle_step(c, scope, s),
        Do::Strictness => back_to_strictness(c, cx.game, scope),
        Do::GoldSmall(on) => c.gold_small = on.then_some(true),
        Do::StepLook(s, p) => set_step_look(c, s, p.as_ref()),
        Do::Bias(n) => if let Some(cat) = scope.cat() { set_bias(c, cat, n) },
        Do::Faint(on) => c.faint.on = on,
        Do::FaintUntil(v) => c.faint.until = v,
    }
}

/// The page's settings back to a new player's; your item edits stay (CurrencyTab reset).
pub fn reset_page(c: &mut Currency, game: Game, cats: &[Cat]) {
    let d = Currency::defaults(game);
    let mine = |k: &Str| cats.iter().any(|x| x.as_str() == k.as_str());
    c.bias.retain(|k, _| !mine(k));
    c.cats.retain(|k, _| !mine(k));
    c.off_by.retain(|k, _| !mine(k));
    c.rulers.retain(|k, _| !mine(k));
    c.cat_mode.retain(|k, _| !mine(k));
    (c.line, c.from, c.steps, c.mult, c.faint) = (d.line, d.from, d.steps, d.mult, d.faint);
    c.drop_old_units();
}
pub fn page_changed(c: &Currency, game: Game, cats: &[Cat]) -> bool {
    let mut plain = c.clone();
    reset_page(&mut plain, game, cats);
    plain != *c
}
/// Whether a page or section has steps, prices or a bias of its own.
pub fn is_custom(c: &Currency, s: Scope) -> bool {
    c.off_by.contains_key(s.key()) || c.rulers.contains_key(s.key()) || s.cat().is_some_and(|cat| bias(c, cat) != 100.)
}
pub fn reset_section(c: &mut Currency, cat: Cat) {
    set_off(c, cat.as_str(), None);
    set_ruler(c, cat.as_str(), None);
    set_bias(c, cat, 100.);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn an_item_says_what_it_shows() {
        let mut e = ItemEdit { mult: Some(1.5), ..Default::default() };
        for (to, section, own) in [(Show::At(4), Mode::Auto, Some(Show::At(4))), (Show::Always, Mode::Auto, Some(Show::Always)), (Show::Auto, Mode::Auto, None), (Show::Auto, Mode::Off, Some(Show::Auto)), (Show::Off, Mode::Auto, Some(Show::Off))] {
            set_show(&mut e, to, section);
            assert_eq!((own_show(&e), e.mult), (own, Some(1.5)));
        }
        assert_eq!(floors(20.), [2., 3., 5., 10., 20.]);
        assert!(floors(1.).is_empty());
    }
    fn fresh() -> Currency { Currency::defaults(Game::Poe1) }
    #[test]
    fn a_step_off_goes_down_and_comes_back() {
        let mut c = fresh();
        toggle_step(&mut c, Scope::Section(Cat::Tattoos), 1);
        assert_eq!(c.off_by.get("tattoos"), Some(&vec![1]));
        toggle_step(&mut c, Scope::All, 2);
        assert_eq!((c.off_by.get("all"), c.off_by.get("tattoos")), (Some(&vec![2]), Some(&vec![1, 2])));
        toggle_step(&mut c, Scope::Page(Kind::Currency), 1);
        assert_eq!((c.off_by.get("currency"), c.off_by.get("tattoos")), (Some(&vec![1, 2]), None));
        toggle_step(&mut c, Scope::Page(Kind::Currency), 1);
        assert_eq!(c.off_by.len(), 1);
    }
    #[test]
    fn modes_and_bias_leave_nothing_at_their_default() {
        let mut c = fresh();
        set_mode(&mut c, Cat::Orbs, Mode::Always);
        set_bias(&mut c, Cat::Orbs, 150.);
        assert!(c.mode(Cat::Orbs) == Mode::Always && bias(&c, Cat::Orbs) == 150.);
        set_mode(&mut c, Cat::Orbs, Mode::Auto);
        set_bias(&mut c, Cat::Orbs, 100.);
        assert_eq!(c, fresh());
    }
    #[test]
    fn whole_tier() {
        let mut items = Edits::new();
        items.insert("A".into(), ItemEdit { price: Some(2.), step: Some(3), ..Default::default() });
        set_items_mode(&mut items, &["A".into(), "B".into()], Mode::Off);
        assert!(items["A"].step == Some(0) && items["B"].step == Some(0));
        set_items_mode(&mut items, &["A".into(), "B".into()], Mode::Auto);
        assert_eq!((items.len(), items["A"].price), (1, Some(2.)));
    }
}
