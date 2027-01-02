//! The whole filter: a saved config, prices and the game's tables give the
//! file (compose.ts, and what store.ts does around it).

use crate::chancing::ChanceBase;
use crate::build_rules::{self, BuildInput, Switches};
use crate::cats::{Cat, Mode};
use crate::clusters::ClusterPrice;
use crate::currency::{self, Currency, Edits, PerUnit};
use crate::doc::{self, Doc};
use crate::economy::{Drops, Index, Lookup, Market, Market2, NET_GROUPS, NoPrices, Price, Prices2};
use crate::edits::{self, Edit, Status, What};
use crate::label_look;
use crate::matcher::Matcher;
use crate::own_rules::{self, OwnRule};
use crate::presets::{self, Presets};
use crate::rows::{Extra, Row, gem_lines};
use crate::safety::{self, NetList, SafetyNet};
use crate::step_hold::{self, PriceReview, Review, StepHold, StepMove};
use crate::tuning::Game;
use crate::weight_settings::{self, Weights, from_pts};
use crate::{Ctx, GameTables, LEVELS_IN_FILE, Str, chancing, dust, flask_weights, gem_bases, id_mods, js, levelling, levelling_gear, loot, map_floor, names2, own_base, tables_gen as t, weights};
use serde_json::{Map, Value};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, OnceLock};

/// The skeleton's `# TYPE:` word for each level.
pub const LEVEL_IDS: [&str; 7] = ["0-SOFT", "1-REGULAR", "2-SEMI-STRICT", "3-STRICT", "4-VERY-STRICT", "5-UBER-STRICT", "6-UBER-PLUS-STRICT"];

/// What the generator reads of a saved loot filter (LootFilterWidget). The
/// rest of what was saved is kept as it is.
#[derive(Debug, Clone)]
pub struct Config {
    pub level: usize,
    pub edits: Vec<Edit>,
    pub rules: Vec<OwnRule>,
    pub build_rules: Switches,
    pub presets: Presets,
    pub safety_net: SafetyNet,
    /// Drops you told the net to leave: kind and base, and the price then.
    pub net_dismissed: HashMap<Str, f64>,
    pub rest: Map<String, Value>,
}
impl Config {
    pub fn read(v: &Value, game: Game) -> Config {
        Config::read_as(v, game, false)
    }
    /// `restored`: from an old save point.
    pub fn read_as(v: &Value, game: Game, restored: bool) -> Config {
        let list = |k: &str| v[k].as_array().map_or(&[][..], |l| l);
        Config {
            level: v["neversink"]["level"].as_f64().map_or(1.0, |n| js::round(n).clamp(0.0, 6.0)) as usize,
            edits: list("edits").iter().filter_map(Edit::read).collect(),
            rules: list("rules").iter().filter_map(OwnRule::read).collect(),
            build_rules: Switches::read(&v["buildRules"]),
            presets: Presets::read(&v["presets"], game, restored),
            safety_net: SafetyNet::read(&v["safetyNet"]),
            net_dismissed: v["netDismissed"].as_object().into_iter().flatten().filter_map(|(k, n)| Some((Str::from(k.as_str()), n.as_f64()?))).collect(),
            rest: v.as_object().cloned().unwrap_or_default(),
        }
    }
    /// A new player's: the Loot sections and the rare weights on, Regular.
    pub fn fresh(game: Game) -> Config {
// No presets at all: one with only some of its parts is read as an old save, and moved.
        let mut c = Config::read(&serde_json::json!({ "ownBase": true, "neversink": { "level": 1 } }), game);
        c.presets.currency.on = true;
        c.presets.weights = Weights { on: true, ..Weights::defaults(game) };
        c
    }
    pub fn save(&self) -> Value {
        let mut out = self.rest.clone();
        let mut put = |k: &str, v: Value| out.insert(k.into(), v);
        let json = |v: &dyn erased::Json| v.json();
        put("edits", json(&self.edits));
        put("rules", json(&self.rules));
        put("buildRules", json(&self.build_rules));
        put("presets", json(&self.presets));
        put("safetyNet", json(&self.safety_net));
        put("netDismissed", json(&self.net_dismissed));
        let level = out.entry("neversink").or_insert_with(|| Value::Object(Map::new()));
        if let Some(m) = level.as_object_mut() {
            m.insert("level".into(), self.level.into());
        }
        Value::Object(out)
    }
    /// Without what other filters or older versions could set and ours has no control for.
    pub fn own(mut self, game: Game) -> Config {
        self.presets = self.presets.own(game);
        self.safety_net = SafetyNet { last: self.safety_net.last, ..SafetyNet::read(&Value::Null) };
        self.rest.remove("priceTiers");
        self
    }
    /// Settings from before a change of units, moved once as the app does when it opens them.
    pub fn settle(&mut self, t: &GameTables) {
        let cx = t.ctx(self.presets.currency.tuning_id());
        let c = &mut self.presets.currency;
        if cx.poe2() && c.div_v != Some(2) {
            c.div_reset();
        }
        if self.presets.weights.line_v != 1 {
            weight_settings::line_follows(&cx, &mut self.presets.weights, currency::shown_level(c.mult, self.level));
        }
        if c.slot_v != 1 {
            c.slot_follows(&cx, self.level);
        }
    }
}
mod erased {
    pub trait Json {
        fn json(&self) -> serde_json::Value;
    }
    impl<T: serde::Serialize> Json for T {
        fn json(&self) -> serde_json::Value {
            serde_json::to_value(self).unwrap_or_default()
        }
    }
}

/// Prices at one moment, in chaos.
#[derive(Debug, Clone, Default)]
pub struct Snapshot {
    pub league: Option<Str>,
    pub divine: Option<f64>,
    /// PoE 1: poe.ninja's lines, then last league's for what has none yet.
    pub items: Vec<Price>,
    pub clusters: Vec<ClusterPrice>,
    /// PoE 2.
    pub two: Prices2,
    /// PoE 2: what the safety net goes by, when that differs.
    pub net2: Option<Prices2>,
}
impl Snapshot {
    /// What the other units cost in chaos now.
    pub fn per_unit(&self, poe2: bool) -> PerUnit {
        PerUnit { exalt: self.two.item.get("Exalted Orb").copied().filter(|_| poe2), divine: self.divine }
    }
    fn live(&self) -> impl Iterator<Item = &Price> {
        self.items.iter().filter(|p| !p.day1)
    }
    fn is_empty(&self) -> bool {
        self.items.is_empty() && self.two.item.is_empty() && self.two.unique.is_empty()
    }
}
/// The mods that score identified gear, and the words they're picked by.
pub struct Mods<'a> {
    pub table: &'a id_mods::AffixTable,
    /// Best first; None: the app's own list.
    pub seed: Option<&'a [String]>,
}
/// Holds steps still while prices wobble.
#[derive(Default)]
pub struct HoldInput<'a> {
    pub hold: Option<&'a StepHold>,
    pub league: &'a str,
    /// Milliseconds since 1970.
    pub now: f64,
    pub doubt: Option<&'a dyn Fn(&Row) -> bool>,
}
/// Everything a build reads besides the config.
#[derive(Default)]
pub struct Input<'a> {
    pub prices: Option<&'a Snapshot>,
    pub build: Option<&'a BuildInput>,
    pub mods: Option<Mods<'a>>,
    pub hold: Option<HoldInput<'a>>,
    /// League start mode: shows no less than this level (see `league_start`).
    pub start: Option<usize>,
    pub dust: Option<&'a dust::Table>,
}

/// A built filter: its rules, and what the editor's screens show of it.
pub struct Built {
    pub doc: Doc,
    pub header: Vec<Str>,
    /// How each of your changes went, in their order.
    pub statuses: Vec<Status>,
    /// The Loot sections' items with their prices.
    pub rows: Vec<Row>,
    /// The same while Loot is off: `rows` is empty then, but an item still has its price.
    idle: Vec<Row>,
    /// It was made with prices.
    priced: bool,
    /// What the net shows, and all it knows of now, to remember.
    pub net: NetList,
    pub net_fresh: Option<NetList>,
    pub hold: Option<StepHold>,
    pub review: Vec<PriceReview>,
    pub moved: Vec<StepMove>,
    pub soon: Vec<StepMove>,
    /// White bases by what a Chance Orb's unique is worth, dearest first; none without prices.
    pub chances: Vec<ChanceBase>,
    /// PoE 1: each of `loot::RECIPES`' step, and what its reward is worth.
    pub recipes: Vec<(u8, Option<f64>)>,
    pub game: Game,
    /// Which rules can take an item, once something was looked up.
    index: OnceLock<Arc<crate::matcher::Index>>,
}
impl Built {
    pub fn text(&self) -> String {
        doc::serialize(&self.doc, &self.header)
    }
    /// The rows to look one item up in; none before prices are in.
    pub fn item_rows(&self) -> &[Row] {
        if !self.priced { &[] } else if self.rows.is_empty() { &self.idle } else { &self.rows }
    }
    /// Finds the rule an item hits. The first call reads the whole filter, later ones don't.
    pub fn matcher(&self) -> Matcher<'_> {
        Matcher::kept(self.game, &self.doc, &self.index)
    }
}

/// The step you gave a special row; points you typed decide over it.
pub fn case_step(w: &Weights, items: &Edits, name: &str) -> Option<u8> {
    if w.cases.iter().any(|c| c.0 == name) { None } else { items.get(name)?.step }
}
/// A special row's points: your own, else its step's.
pub fn case_pts(w: &Weights, r: &crate::tables::SetRow) -> f64 {
    const PTS: [f64; 6] = [0.0, 42.0, 54.0, 56.0, 66.0, 80.0];
    w.cases.iter().find(|c| c.0 == *r.name).map_or(PTS[r.fixed.unwrap_or(0) as usize], |c| c.1)
}
/// The rare weights' points for a gear drop with something special on it, as Loot steps.
fn special_edits(cx: &Ctx, w: &Weights, items: &Edits, level: usize) -> Edits {
    const TO_LOOT: [u8; 5] = [0, 1, 2, 4, 5];
    let at = weight_settings::with_line(cx, w, level);
    let loud = weights::loud_at(at.need, &at.loud);
    let mut out = items.clone();
    for r in t::SPECIAL_ROWS {
        let mut e = items.get(r.name).cloned().unwrap_or_default();
        if w.case_off.contains(r.name) {
            e.gone = true;
        } else if let Some(hand) = case_step(w, items, r.name) {
            // 0 hides it.
            e.step = Some(if w.case_always.contains(r.name) { hand.max(1) } else { hand });
        } else {
            let pts = case_pts(w, r);
            let mut step = TO_LOOT[weights::step_of(from_pts(pts), at.need, &loud) as usize];
            if w.case_always.contains(r.name) {
                step = step.max(1);
            }
            if step == 0 { e.gone = true } else { e.step = Some(step) }
        }
        out.insert(r.name.clone(), e);
    }
    out
}

/// Builds one game's filter. Nothing is kept between calls.
pub fn build(t: &GameTables, cfg: &Config, x: &Input) -> Built {
    let p = &cfg.presets;
    let cx = t.ctx(p.currency.tuning_id());
    build_text(&cx, cfg, x, LEVEL_IDS[cfg.level])
}
fn build_text(cx: &Ctx, cfg: &Config, x: &Input, head: &str) -> Built {
    let (p, poe2) = (&cfg.presets, cx.poe2());
    let mut d = doc::parse(&own_base::text(cx, Some(head), x.start, if p.currency.on { p.currency.map_from as f64 } else { 1.0 }));
    let rates = x.prices.map_or(PerUnit::default(), |s| s.per_unit(poe2));
    let c: Currency = presets::migrated(p).at_rates(rates);
    let base_level = own_base::level_in(d.strictness.as_deref());
    let level = currency::shown_level(currency::start_capped(c.mult, x.start, base_level), base_level);

    let ids = match &x.mods {
        Some(m) if p.weights.on && !poe2 => match m.seed {
            Some(s) => id_mods::groups(m.table, s, &p.weights.mult),
            None => id_mods::groups(m.table, t::DEFAULT_SEED, &p.weights.mult),
        },
        _ => vec![],
    };
    weights::apply(cx, &mut d, &weight_settings::with_line(cx, &p.weights, level), &ids);
    drop(ids);
    flask_weights::apply(cx, &mut d, &p.weights, !c.vivid(), level);

    // Prices, as each part asks for them.
    let snap = x.prices.filter(|s| !s.is_empty());
    let items: &[Price] = snap.map_or(&[], |s| &s.items);
    let index = Index::new(items);
    let drops;
    let market2;
    let look: &dyn Lookup = match snap {
        None => &NoPrices,
        Some(s) if poe2 => {
            market2 = Market2 { prices: &s.two, t: cx.tables, not_avg: &p.currency.not_avg, boss_in: &p.currency.boss_in, loot: true };
            &market2
        }
        Some(_) => {
            drops = Drops::new(&index, cx.tables, &p.currency.not_avg, &p.currency.boss_in);
            &drops
        }
    };

    let mut held = step_hold::Output::default();
    let mut holds = false;
    let edits_ = special_edits(cx, &p.weights, &c.items, level);
    let mut idle = vec![];
    let rows = {
        let live: Vec<Price>;
        let gems = match snap {
            Some(s) if !poe2 => gem_lines(if s.items.iter().any(|p| p.day1) {
                live = s.live().filter(|p| p.kind == "SkillGem").cloned().collect();
                &live
            } else {
                &s.items
            }),
            _ => vec![],
        };
        let extra = Extra { gems: &gems, clusters: snap.filter(|_| !poe2).map_or(&[], |s| &s.clusters) };
        let no = |_: &Row| false;
        let mut adjust = |rows: Vec<Row>, eff: &currency::Eff| {
            let Some(h) = x.hold.as_ref().filter(|_| snap.is_some()) else { return rows };
            let input = step_hold::Input { hold: h.hold, league: h.league, now: h.now, review: Review::read(p.currency.review.as_ref()), doubt: h.doubt.unwrap_or(&no), rates };
            let (rows, out) = step_hold::hold(rows, eff, &input);
            held = out;
            holds = true;
            rows
        };
        if !c.on && snap.is_some() { idle = crate::rows::rows(cx, look, &edits_, &extra) }
        loot::apply(cx, &mut d, &c, &edits_, x.start, &loot::Prices { look, extra }, &mut adjust)
    };
    if !poe2 {
        map_floor::apply(&mut d, &c);
    }

    let none = BuildInput::default();
    let b = x.build.unwrap_or(&none);
    if c.on {
        let mut top = if poe2 {
            let mut v = own_base::vaal_uniques();
            let from = weights::first_ilvl(cx);
            v.extend(own_base::oversocketed((p.weights.on && !p.weights.off.contains(&weight_settings::Wk::Xsock)).then(|| (weights::gear_classes(cx), from))));
            v
        } else {
            vec![levelling_gear::questlike()]
        };
        top.extend(levelling_gear::blocks(cx, &c, &p.weapons, &levelling_gear::Build { weapons: &b.weapon_classes, rare_bases: &b.rare_bases }, Some(level)));
        d.insert_top(top);
    }
    let lv = if c.on && !poe2 { levelling::conds(cx, &c, None) } else { None };
    own_base::gear_hide_from(cx, &mut d, lv.as_deref());
    if x.build.is_some() {
        d.insert_top(build_rules::blocks(cx, b, &cfg.build_rules));
    }
    if !poe2 {
        let list = match (x.dust, snap) {
            (Some(table), Some(_)) if p.dust.on && p.dust.from_prices => table.bases(items, p.dust.line),
            _ => vec![],
        };
        d.insert_top(presets::blocks(cx, p, &list, &b.weapon_classes));
    } else if p.ms_boots.on {
        d.insert_top(vec![presets::speed_boots(cx)]);
    }
    let mut chances = vec![];
    if let Some(divine) = snap.and_then(|s| s.divine).filter(|v| p.chancing.on && *v > 0.0) {
        chances = chancing::bases(look, cx.uniques.list.iter().map(|b| b.base.clone()));
        d.insert_top(chancing::blocks(&chances, chancing::Lines::of(&p.chancing, divine), &p.chancing));
    }
    let recipes = if poe2 { vec![] } else {
        let eff = currency::Eff::new(*cx, &c, &edits_, base_level, x.start);
        loot::RECIPES.iter().map(|r| (loot::recipe_step(&eff, r.id, look), loot::recipe_worth(&eff, r, look))).collect()
    };
    let own = own_rules::blocks(cx, &cfg.rules, &d);
    d.insert_top(own);

    let on_net = |e: &&Edit| e.rule == safety::TYPE;
    let mut statuses = edits::apply(&mut d, &cfg.edits.iter().filter(|e| !on_net(e)).collect::<Vec<_>>());
    presets::change(&mut d, p);
    if c.on && !poe2 {
        presets::levelling_only(&mut d);
    }
    gem_bases::rename(cx, &mut d);

    let (net, net_fresh) = if cfg.safety_net.on { net(cx, cfg, &d, snap, &index) } else { Default::default() };
    let mut blocks = safety::blocks(&net);
    for b in &mut blocks {
        if p.colour_blind.on {
            presets::colour_blind(b);
        }
        presets::bigger_label(b, &p.bigger);
        if p.volume.on && p.volume.percent < 100.0 {
            presets::scale_volume(b, p.volume.percent);
        }
    }
    d.insert_top(blocks);

    let late: Vec<&Edit> = cfg.edits.iter().filter(on_net).collect();
    for (e, mut s) in late.iter().zip(edits::apply(&mut d, &late)) {
        let tier = match &e.what {
            What::Style { tier, .. } | What::Visibility { tier, .. } | What::Stack { tier, .. } | What::Number { tier, .. } | What::Item { tier, .. } => tier.as_str(),
            _ => "",
        };
        let net_tier = matches!(tier, "items" | "uniques") || tier.strip_prefix("stacks").is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
        if !s.ok && cfg.safety_net.on && net_tier && !d.blocks().any(|b| b.kind == safety::TYPE && b.tier == tier) {
            s = Status { ok: true, blocks: 0, message: Some(crate::l!("Waits until the safety net lists something for this rule.")), ..s };
        }
        statuses.push(s);
    }
    label_look::apply(&mut d, &p.look, |b| presets::label_floor(b, &p.bigger));
    gem_bases::rename(cx, &mut d);
    names2::drop_unknown(cx, &mut d, c.on);
    if poe2 {
        if let Some(n) = &cx.tables.names {
            n.keep(&mut d);
        }
        names2::keep_conditions2(&mut d);
    }
    if !poe2 {
        map_floor::tint(&mut d, p.colour_blind.on);
    }
    // An item's own rule that lost its only name is out of the file: say so.
    for id in d.blocks().filter(|b| b.kind == edits::OWN && b.disabled).filter_map(|b| b.edit_id) {
        if let Some(s) = statuses.iter_mut().find(|s| s.id == id && s.ok) {
            (s.ok, s.unnamed, s.message) = (false, true, Some(crate::l!("The filter can't name this item, so its rule is left out")));
        }
    }
    let mut rows = rows;
    if !poe2 && c.map_normal == Some(Mode::Auto) {
        // Today's app lists normal maps twice when they go by price.
        let own = |r: &Row| edits_.get(&r.name).is_some_and(|e| e.step.is_some() || e.supply == Some(1.0));
        let twice: Vec<Row> = rows.iter().filter(|r| r.cat == Cat::Mapnormal && !own(r)).cloned().collect();
        rows.extend(twice);
    }
    rows.retain(|r| r.name != "INCOMPLETE" && !r.name.starts_with("[DNT]"));
    // In the edits' own order, as you made them.
    statuses.sort_by_key(|s| cfg.edits.iter().position(|e| e.id == s.id));
    let count = cfg.edits.len() - cfg.edits.iter().filter(|e| stale(e, &statuses)).count();
    Built {
        doc: d,
        header: header(base_level, count),
        statuses,
        rows,
        idle,
        priced: snap.is_some(),
        net,
        net_fresh,
        hold: holds.then_some(held.next),
        review: held.review,
        moved: held.moved,
        soon: held.soon,
        chances,
        recipes,
        game: cx.tables.game,
        index: OnceLock::new(),
    }
}
/// A change to a rule our own filter doesn't have.
fn stale(e: &Edit, statuses: &[Status]) -> bool {
    !e.rule.starts_with("woke->") && statuses.iter().any(|s| s.id == e.id && !s.ok)
}
/// Takes out the changes that no longer fit, as the app does after each build.
pub fn drop_stale(cfg: &mut Config, built: &Built) {
    cfg.edits.retain(|e| !stale(e, &built.statuses));
}
pub fn header(level: usize, changes: usize) -> Vec<Str> {
    let s = if changes == 1 { "" } else { "s" };
    vec![
        crate::l!("# WOKE-LOOT-FILTER-EDITOR"),
        Str::from(format!("# woke-poe-trade's own loot filter, {}, with {changes} change{s}.", LEVELS_IN_FILE[level])),
        crate::l!("# This file is rewritten on every save from the loot filter editor; change it there."),
        Str::new(),
    ]
}

fn net(cx: &Ctx, cfg: &Config, d: &Doc, snap: Option<&Snapshot>, index: &Index) -> (NetList, Option<NetList>) {
    if cx.poe2() {
        let divine = snap.and_then(|s| s.divine).filter(|v| *v > 0.0);
        return (snap.zip(divine).map(|(s, div)| safety::net2(cx, d, s.net2.as_ref().unwrap_or(&s.two), div)).unwrap_or_default(), None);
    }
    let (line, last) = (cfg.safety_net.min_chaos, cfg.safety_net.last.as_ref());
    let old = safety::Last::new(last, line);
    let verdicts = match snap {
        Some(s) => {
            let market = Market::safety(index, cx.tables);
            let priced: HashSet<Str> = s.live().map(|p| p.kind.clone()).collect();
            safety::audit(cx.tables, d, &safety::WithLast { live: &market, last: old, priced }, line)
        }
        None => safety::audit(cx.tables, d, &old, line),
    };
    let said_no = |kind: &str, base: &Str| cfg.net_dismissed.get(format!("{kind}|{base}").as_str()).copied();
    let mut net = safety::from_audit(&verdicts, |v| said_no(v.group.kind, &v.base).is_some_and(|at| v.chaos < at * 2.0));
    if snap.is_some() {
        let fresh = NetList { line: Some(line), ..safety::valuable(&verdicts) };
        return (net, Some(fresh));
    }
    if let Some(stacks) = last.filter(|l| l.line.is_none_or(|was| line <= was)).and_then(|l| l.stacks.as_ref()) {
        let listed: HashSet<&Str> = d.blocks().flat_map(|b| &b.conditions).filter(|c| c.key == "BaseType").flat_map(|c| &c.values).collect();
        let held = |b: &Str| NET_GROUPS.iter().any(|g| !g.unique && said_no(g.kind, b).is_some());
        let kept: Vec<_> = stacks.iter().map(|(n, l)| (*n, l.iter().filter(|b| listed.contains(b) && !held(b)).cloned().collect::<Vec<_>>())).filter(|s| !s.1.is_empty()).collect();
        net.stacks = (!kept.is_empty()).then_some(kept);
    }
    (net, None)
}

/// League start mode's cap: the first days of a PoE 1 league, until prices settle.
pub struct LeagueStart<'a> {
    pub league: &'a str,
    /// Milliseconds since 1970.
    pub started_at: Option<f64>,
    pub now: f64,
    /// The league you turned it off in.
    pub off_in: Option<&'a str>,
    /// Once settled it stays settled: the league it did.
    pub settled_in: Option<&'a str>,
}
pub fn settled(items: &[Price]) -> bool {
    let mut moves: Vec<f64> = items.iter().filter(|i| (i.kind == "Currency" || i.kind == "Fragment") && !i.day1 && i.chaos > 0.0).filter_map(|i| Some((i.chaos / i.d1.filter(|d| *d > 0.0)? - 1.0).abs())).collect();
    moves.sort_by(f64::total_cmp);
    moves.len() >= 30 && moves[moves.len() / 2] < 0.15
}
pub fn league_start(game: Game, x: &LeagueStart, items: &[Price]) -> Option<usize> {
    let from = x.started_at?;
    let old = x.league.is_empty() || x.league == "Standard" || x.league == "Hardcore" || x.off_in == Some(x.league) || x.settled_in == Some(x.league);
    let first_days = x.now >= from && x.now < from + 3.0 * 86_400_000.0;
    (game == Game::Poe1 && !old && first_days && !settled(items)).then_some(2)
}

