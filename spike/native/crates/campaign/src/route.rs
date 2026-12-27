//! The route: the guide's text read into steps, and the rules that move it on as
//! you play. The text and its area table are the app's shared data files.
use serde::Deserialize;
use indexmap::IndexMap;
use std::collections::{HashMap, HashSet};
use woke_base::text::{is_space, trim, trim_end, trim_start};

type Row = (String, i64, i64, bool, bool, Option<String>, Vec<String>);
#[derive(Deserialize, Clone, PartialEq, Debug)]
#[serde(from = "Row")]
pub struct Area { pub name: String, pub act: i64, pub level: i64, pub town: bool, pub waypoint: bool, pub parent: Option<String>, pub crafts: Vec<String> }
impl From<Row> for Area {
    fn from((name, act, level, town, waypoint, parent, crafts): Row) -> Area { Area { name, act, level, town, waypoint, parent, crafts } }
}

#[derive(Deserialize, Clone, Default)]
#[serde(default)]
pub struct Data {
    /// In the file's order: the search shows zones of one name in it.
    pub areas: IndexMap<String, Area>,
    pub quests: HashMap<String, String>,
    /// Where the route starts, and its first town.
    pub start: Option<(String, String)>,
}
impl Data {
    fn town(&self, id: &str) -> bool { self.areas.get(id).is_some_and(|a| a.town) }
    fn name(&self, id: &str) -> String { self.areas.get(id).map_or(id, |a| &a.name).into() }
    fn first(&self) -> (&str, &str) { self.start.as_ref().map_or(("1_1_1", "1_1_town"), |(a, t)| (a, t)) }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct Options {
    /// Trials and other stops worth doing on a fresh league.
    pub league_start: bool,
    /// Siosa's gem stop in act 3.
    pub library: bool,
    pub bandit: Bandit,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Bandit { Kill, Oak, Kraityn, Alira }
impl Default for Options { fn default() -> Options { Options { league_start: true, library: true, bandit: Bandit::Kill } } }
impl Options {
    fn defines(self, word: &str) -> bool {
        match word {
            "LEAGUE_START" => self.league_start,
            "LIBRARY" => self.library,
            "BANDIT_KILL" => self.bandit == Bandit::Kill,
            "BANDIT_OAK" => self.bandit == Bandit::Oak,
            "BANDIT_KRAITYN" => self.bandit == Bandit::Kraityn,
            "BANDIT_ALIRA" => self.bandit == Bandit::Alira,
            _ => false,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind { Text, Area, Town, Kill, Quest, Item, Waypoint, Portal, Logout, Trial, Craft, Dir, Generic }
#[derive(Clone, PartialEq, Debug)]
pub struct Part { pub kind: Kind, pub text: String }
pub fn text(parts: &[Part]) -> String { parts.iter().map(|p| p.text.as_str()).collect() }
/// On one line, as the timeline and the hint have it.
pub fn flat(parts: &[Part]) -> String { text(parts).split(is_space).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ") }

#[derive(Clone, PartialEq, Debug)]
pub struct Step {
    pub index: usize,
    pub act: i64,
    pub parts: Vec<Part>,
    pub subs: Vec<Vec<Part>>,
    /// Where you are before and after it.
    pub before: String,
    pub after: String,
    /// "Recommended Level: 16" from its sub-lines.
    pub level: Option<i64>,
    /// Recipes to pick up after it, in the zone it leaves you in, and that zone.
    pub crafts: Vec<String>,
    pub crafts_at: String,
}
impl Step {
    fn enters(&self, id: &str) -> bool { self.after == id && self.before != id }
    fn fights(&self, data: &Data) -> bool { self.after != self.before && data.areas.get(&self.after).is_some_and(|a| !a.town) }
}

#[derive(Default, Debug)]
pub struct Route {
    pub steps: Vec<Step>,
    /// The first step of each act.
    pub acts: Vec<(i64, usize)>,
    /// Where the crafting steps now part of the one before were, in the old numbering.
    pub folded: Vec<usize>,
    /// The last step into a zone with monsters.
    last_fight: Option<usize>,
}

const TRIAL: &str = "Trial of Ascendancy";
const CRAFT: &str = "Crafting recipe";
const DIRS: [&str; 8] = ["↑", "↗", "→", "↘", "↓", "↙", "←", "↖"];

/// A typo in the guide's own files, which stay as they come.
pub fn arena_name(name: &str) -> &str { if name == "The Bring King's Throne" { "The Brine King's Throne" } else { name } }
/// "Ryslatha, the Puppet Mistress" is "Ryslatha" on the card.
pub fn short_boss(name: &str) -> &str { let n = name.split(',').next().unwrap_or(name); trim(n.strip_prefix("High Templar ").unwrap_or(n)) }

/// A `{kill|Hillock}` of a step's line: where you are before and after it, and
/// the step's number.
pub struct Fragment { pub raw: String, pub before: String, pub after: String, pub step: usize }
struct Reader<'a> { data: &'a Data, area: String, last_town: String, portal: Option<String>, recipes: Vec<String>, craft_area: String, seen: Option<Vec<Fragment>> }
impl Reader<'_> {
    fn enter(&mut self, id: &str) {
        if self.data.town(id) { self.last_town = id.into() }
        self.area = id.into();
    }
    fn part(&mut self, raw: &str) -> Option<Part> {
        let mut words = raw.split('|');
        let kind = words.next()?;
        let first = words.next();
        let arg = first.unwrap_or("");
        let of = |kind, text: String| Some(Part { kind, text });
        match kind {
            "enter" => { self.enter(arg); of(if self.data.town(arg) { Kind::Town } else { Kind::Area }, self.data.name(arg)) }
            "area" => of(Kind::Area, self.data.name(arg)),
            "arena" => of(Kind::Area, arena_name(arg).into()),
            "kill" => of(Kind::Kill, short_boss(arg).into()),
            "logout" => { self.enter(&self.last_town.clone()); self.portal = None; of(Kind::Logout, "Portal scroll / logout".into()) }
            "waypoint" if !arg.is_empty() => { self.enter(arg); of(Kind::Waypoint, format!("Waypoint to {}", self.data.name(arg))) }
            "waypoint" | "waypoint_get" => of(Kind::Waypoint, "waypoint".into()),
            "portal" => {
                if arg == "set" { self.portal = Some(self.area.clone()); return of(Kind::Portal, "portal".into()) }
                if arg != "use" { return None }
                let town = self.data.town(&self.area);
                match self.portal.clone().filter(|p| *p != self.area && town) {
                    Some(back) => { self.enter(&back); self.portal = None; }
                    None => {
                        if !town { self.portal = Some(self.area.clone()) }
                        if let Some(t) = self.data.areas.get(&self.area).and_then(|a| a.parent.clone()).filter(|t| !t.is_empty()) { self.enter(&t) }
                    }
                }
                of(Kind::Portal, "portal".into())
            }
            "quest" => of(Kind::Quest, self.data.quests.get(arg).map_or(arg, |q| q).into()),
            "quest_text" => of(Kind::Item, arg.into()),
            "generic" => of(Kind::Generic, arg.into()),
            "trial" => of(Kind::Trial, TRIAL.into()),
            "ascend" => { self.enter(&self.last_town.clone()); of(Kind::Trial, format!("{} Labyrinth", woke_base::text::capital(arg))) }
            "crafting" => {
                self.craft_area = first.map_or_else(|| self.area.clone(), str::to_owned);
                self.recipes = self.data.areas.get(&self.craft_area).map(|a| a.crafts.clone()).unwrap_or_default();
                of(Kind::Craft, if self.recipes.is_empty() { "crafting recipe".into() } else { format!("crafting recipe ({})", self.recipes.join(", ")) })
            }
            "dir" => of(Kind::Dir, arg.parse::<f64>().ok().map_or("", |d| DIRS[(d.rem_euclid(360.) / 45.) as usize % 8]).into()),
            _ => None,
        }
    }
    /// `step`: the line is one, of this number.
    fn line(&mut self, mut rest: &str, step: Option<usize>) -> Vec<Part> {
        let mut parts: Vec<Part> = vec![];
        while let Some(c) = rest.chars().next() {
            // "#comment": the route's writer's own notes.
            if c == '#' { break }
            if c == '{' {
                match rest[1..].split_once('}').filter(|(raw, _)| !raw.is_empty()) {
                    Some((raw, after)) => {
                        let before = step.filter(|_| self.seen.is_some()).map(|_| self.area.clone());
                        parts.extend(self.part(raw));
                        if let (Some(before), Some(step), Some(seen)) = (before, step, &mut self.seen) { seen.push(Fragment { raw: raw.into(), before, after: self.area.clone(), step }) }
                        rest = after;
                    }
                    None => rest = &rest[1..],
                }
                continue
            }
            let end = rest.find(['{', '#']).unwrap_or(rest.len());
            if !parts.is_empty() || !trim(&rest[..end]).is_empty() { parts.push(Part { kind: Kind::Text, text: rest[..end].into() }) }
            rest = &rest[end..];
        }
        while parts.last().is_some_and(|p| p.kind == Kind::Text && trim(&p.text).is_empty()) { parts.pop(); }
        if let Some(p) = parts.last_mut().filter(|p| p.kind == Kind::Text) { p.text = trim_end(&p.text).into() }
        parts
    }
}

/// "Get {crafting}" and nothing else.
fn is_craft_only(parts: &[Part]) -> bool {
    parts.iter().filter(|p| p.kind == Kind::Craft).count() == 1 && parts.iter().all(|p| p.kind == Kind::Craft || (p.kind == Kind::Text && trim(&p.text).eq_ignore_ascii_case("get")))
}
/// The number after `word` and spaces, the first time there is one. Any case.
fn number_after(s: &str, word: &str, spaces: bool) -> Option<i64> {
    let low = s.to_ascii_lowercase();
    low.match_indices(word).find_map(|(i, _)| {
        let rest = &s[i + word.len()..];
        let t = trim_start(rest);
        if spaces && t.len() == rest.len() { return None }
        t[..t.bytes().take_while(u8::is_ascii_digit).count()].parse().ok()
    })
}

/// `sources`: the guide's files, in the order of the acts.
pub fn read(sources: &[&str], data: &Data, options: Options) -> Route { go(sources, data, options, false).0 }
/// With what its steps' lines are made of, for what is where.
pub fn read_all(sources: &[&str], data: &Data, options: Options) -> (Route, Vec<Fragment>) { let (r, f) = go(sources, data, options, true); (r, f.unwrap_or_default()) }
fn go(sources: &[&str], data: &Data, options: Options, all: bool) -> (Route, Option<Vec<Fragment>>) {
    let first = data.first();
    let mut r = Reader { data, area: first.0.into(), last_town: first.1.into(), portal: None, recipes: vec![], craft_area: String::new(), seen: all.then(Vec::new) };
    let mut out = Route::default();
    let mut old = 0;
    // Lines under a folded crafting line say how to get through the zone: they go to the next step.
    let mut held: Option<Vec<Vec<Part>>> = None;
    let mut act = 1;
    for source in sources {
        let mut cond: Vec<bool> = vec![];
        for line in source.split(['\n', '\r']).map(trim).filter(|l| !l.is_empty()) {
            if let Some(name) = line.strip_prefix("#section") {
                act = number_after(name, "act", true).unwrap_or(act);
                if !out.acts.iter().any(|a| a.0 == act) { out.acts.push((act, out.steps.len())) }
                continue
            }
            if line.starts_with("#endif") { cond.pop(); continue }
            if let Some((yes, word)) = line.strip_prefix("#ifdef").map(|w| (true, w)).or_else(|| line.strip_prefix("#ifndef").map(|w| (false, w)))
                .and_then(|(yes, w)| Some((yes, w.strip_prefix(is_space)?.split(is_space).find(|w| !w.is_empty())?))) {
                cond.push(options.defines(word) == yes);
                continue
            }
            if cond.contains(&false) { continue }
            if let Some(sub) = line.strip_prefix("#sub") {
                if out.steps.is_empty() { continue }
                let parts = r.line(trim_start(sub), None);
                let prev = out.steps.last_mut().expect("checked");
                if let Some(level) = number_after(&text(&parts), "recommended level:", false) { prev.level = Some(level) }
                else if !parts.is_empty() { held.as_mut().unwrap_or(&mut prev.subs).push(parts) }
                continue
            }
            if line.starts_with('#') { continue }
            let before = r.area.clone();
            let parts = r.line(line, Some(out.steps.len()));
            if parts.is_empty() { continue }
            if let Some(prev) = out.steps.last_mut().filter(|_| is_craft_only(&parts)) {
                if r.recipes.is_empty() { prev.crafts.push(CRAFT.into()) } else { prev.crafts.extend(r.recipes.iter().cloned()) }
                prev.crafts_at.clone_from(&r.craft_area);
                held.get_or_insert_default();
                out.folded.push(old);
                old += 1;
                continue
            }
            old += 1;
            out.steps.push(Step { index: out.steps.len(), act, parts, subs: held.take().unwrap_or_default(), before, after: r.area.clone(), level: None, crafts: vec![], crafts_at: String::new() });
        }
    }
    out.last_fight = out.steps.iter().rposition(|s| s.fights(data));
    (out, r.seen)
}

// ---- moving on ----

/// How far ahead a zone may move the route: a visit to a town or a detour never
/// jumps to some later step in the same town.
const AHEAD: usize = 14;

/// A visit to a town that moved the route on, from a zone with monsters: where
/// the route was, and the zone left. A portal home from the middle of a zone looks
/// the same as going home once it's done, so going back in takes the route back.
#[derive(Clone, PartialEq, Debug, Deserialize, serde::Serialize)]
pub struct Trip { pub step: usize, pub area: String }
/// The step before you went from one area to another, and the one that moved it to.
pub struct Move<'a> { pub prev: usize, pub step: usize, pub from: &'a str, pub to: &'a str }
impl Move<'_> {
    pub fn step_after(&self, trip: Option<&Trip>) -> usize { trip.filter(|t| self.to == t.area && self.step == self.prev).map_or(self.step, |t| t.step) }
    /// The trip to keep: a new one, or the one before through towns and places off the route.
    pub fn next_trip(&self, trip: Option<&Trip>, data: &Data, on_route: impl Fn(&str) -> bool) -> Option<Trip> {
        let to_town = data.town(self.to);
        if to_town && on_route(self.from) && !data.town(self.from) && self.step > self.prev { return Some(Trip { step: self.prev, area: self.from.into() }) }
        trip.filter(|t| self.to != t.area && (to_town || !on_route(self.to))).cloned()
    }
}

/// Steps ticked out of order, without those the route has come past.
fn past_ticks(mut step: usize, mut ticked: Vec<usize>) -> (usize, Vec<usize>) {
    ticked.retain(|d| *d >= step);
    ticked.sort_unstable();
    ticked.dedup();
    while ticked.first() == Some(&step) { ticked.remove(0); step += 1; }
    (step, ticked)
}

impl Route {
    pub fn act_start(&self, act: i64) -> Option<usize> { self.acts.iter().find(|a| a.0 == act).map(|a| a.1) }
    /// A step saved before crafting steps were folded, in today's numbering.
    pub fn from_old(&self, old: usize) -> usize { old - self.folded.iter().filter(|f| **f < old).count() }

    /// The recipes of the zone a step is done in: from the steps before it that
    /// are still in that zone, and its own when it doesn't leave.
    pub fn zone_crafts(&self, step: usize) -> Vec<String> {
        let Some(at) = self.steps.get(step) else { return vec![] };
        let mut from = step;
        while from > 0 { from -= 1; if self.steps[from].before != at.before { break } }
        let mut out: Vec<String> = vec![];
        for c in self.steps[from..=step].iter().filter(|s| s.crafts_at == at.before).flat_map(|s| &s.crafts) { if !out.contains(c) { out.push(c.clone()) } }
        out
    }

    /// The route took you to `area` before `step`, or starts there.
    fn been_to(&self, step: usize, area: &str, data: &Data) -> bool {
        step > 0 && (data.start.as_ref().map(|s| s.0.as_str()).or(self.steps.first().map(|s| s.before.as_str())) == Some(area) || self.steps.iter().take(step).any(|s| s.after == area))
    }

    /// The step after entering an area, or the same one when it isn't the next stop.
    pub fn on_enter(&self, step: usize, area: &str, data: &Data) -> usize {
        let end = self.steps.len().min(step + AHEAD);
        // Towns come up again and again, and so does a zone the route has been
        // through (a waypoint back, a death): a trip there never moves the route past a
        // zone you haven't been to. Past the last such zone nothing later could
        // catch up, so there it does.
        let back = data.town(area) || self.been_to(step, area, data);
        let mut skips = false;
        for i in step..end {
            let s = &self.steps[i];
            if s.enters(area) { return if skips && self.last_fight.is_some_and(|l| i < l) { step } else { i + 1 } }
            if back && s.fights(data) { skips = true }
        }
        if back { return step }
        // Far ahead (part of the route skipped, or progress lost): only a zone it hasn't been to.
        let Some(act) = data.areas.get(area).map(|a| a.act) else { return step };
        self.steps.iter().skip(end).take_while(|s| s.act <= act + 1).find(|s| s.enters(area)).map_or(step, |s| s.index + 1)
    }

    /// PoE 2's acts that are a plain list of zones, played in any order: entering
    /// one ticks its own step only, kept in `ticked` until the route comes to it.
    /// None: not a zone of such an act.
    pub fn on_enter_listed(&self, step: usize, area: &str, data: &Data, listed: &[i64], ticked: &[usize]) -> Option<(usize, Vec<usize>)> {
        let row = data.areas.get(area).filter(|r| !r.town && listed.contains(&r.act))?;
        // One zone with two ids (a change in the story) is one step.
        let i = self.steps.iter().position(|s| listed.contains(&s.act) && s.before != s.after
            && (s.after == area || (s.act == row.act && data.areas.get(&s.after).is_some_and(|a| a.name == row.name))))?;
        if i < step { return Some((step, ticked.to_vec())) }
        // From an earlier act the route comes to this one's first: a zone skipped in an act behind never holds up the next.
        let start = self.act_start(self.steps[i].act).unwrap_or(i);
        let mut from = step;
        if step < start {
            // Far behind in the guide's own acts (another character): the usual rules.
            if self.steps.get(step).is_some_and(|s| !listed.contains(&s.act) && s.act < self.steps[i].act - 1) { return None }
            from = start;
        }
        Some(past_ticks(from, ticked.iter().copied().chain([i]).collect()))
    }
    /// Moved on by hand past zones already ticked.
    pub fn skip_ticked(step: usize, ticked: &[usize]) -> (usize, Vec<usize>) { past_ticks(step, ticked.to_vec()) }

    /// The steps from `step` on that are done in `area`.
    fn here<'a>(&'a self, step: usize, area: &'a str) -> impl Iterator<Item = &'a Step> { self.steps.iter().skip(step).take(AHEAD).take_while(move |s| s.before == area) }
    /// Izaro's line in `area`: past the trial coming up there. Not one done early, before steps elsewhere.
    pub fn on_trial(&self, step: usize, area: &str) -> usize {
        self.here(step, area).find(|s| s.parts.iter().any(|p| p.kind == Kind::Trial && p.text == TRIAL)).map_or(step, |s| s.index + 1)
    }
    /// A boss dead in `area`: past that kill. Never past another boss's.
    pub fn on_kill(&self, step: usize, area: &str, boss: &str) -> usize {
        let kills = |s: &Step| s.parts.iter().any(|p| p.kind == Kind::Kill);
        self.here(step, area).find(|s| kills(s)).filter(|s| s.parts.iter().any(|p| p.kind == Kind::Kill && p.text == boss)).map_or(step, |s| s.index + 1)
    }

    /// The next zone with monsters, for your level against it while in town.
    pub fn next_fight(&self, step: usize, data: &Data) -> Option<(&str, i64)> {
        self.steps.iter().skip(step).find_map(|s| data.areas.get(&s.after).filter(|a| !a.town && a.level > 0).map(|a| (s.after.as_str(), a.level)))
    }
    /// Where you probably are on a route made again (its options changed). 0: not found.
    pub fn resync(&self, area: &str) -> usize { self.steps.iter().position(|s| s.enters(area)).map_or(0, |i| i + 1) }
    /// A step saved before acts 5 and 6 were on the route, or while they were laid out another way.
    pub fn in_late_acts(&self, step: usize, area: &str, act: Option<i64>) -> usize {
        let Some(from) = self.act_start(5).filter(|f| step > *f) else { return step };
        from.max(match self.resync(area) { 0 => act.and_then(|a| self.act_start(a)).unwrap_or(0), i => i })
    }
    /// A step saved on another edition of the route: the nearest one done in the zone you were last in.
    pub fn near(&self, step: usize, area: &str) -> usize {
        self.steps.iter().filter(|s| s.before == area).min_by_key(|s| s.index.abs_diff(step)).map_or(step, |s| s.index)
    }

    /// The step you're on and those after it, without those ticked ahead.
    pub fn upcoming(&self, step: usize, count: usize, ticked: &[usize]) -> Vec<&Step> {
        self.steps.iter().skip(step).filter(|s| !ticked.contains(&s.index)).take(count).collect()
    }
    /// The last steps done, oldest first.
    pub fn behind(&self, step: usize, count: usize) -> &[Step] { let end = step.min(self.steps.len()); &self.steps[step.saturating_sub(count).min(end)..end] }
    /// Steps done of this act's, and how many it has.
    pub fn act_progress(&self, step: usize) -> Option<(usize, usize)> {
        let act = self.steps.get(step)?.act;
        let all = self.steps.iter().filter(|s| s.act == act);
        Some((all.clone().filter(|s| s.index < step).count(), all.count()))
    }
}

/// The step's line about where to go: not shopping, chat commands or levels.
pub fn hint(step: &Step) -> Option<String> {
    const NOT: [&str; 6] = ["vendor", "buy", "put", "type", "farm level", "high chance"];
    step.subs.iter().map(|s| flat(s)).find(|t| {
        let low = t.to_lowercase();
        !t.is_empty() && !NOT.iter().any(|n| low.strip_prefix(n).is_some_and(|r| !r.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_')))
    })
}

/// PoE 2's shared guide file.
#[derive(Deserialize, Clone, Default)]
#[serde(default)]
pub struct Guide2 {
    pub commit: String,
    pub start: Option<(String, String)>,
    pub areas: IndexMap<String, Area>,
    /// The lowest and highest level the guide suggests for a zone.
    pub recommend: HashMap<String, (i64, i64)>,
    pub route: String,
    /// The acts that are a plain list of zones.
    #[serde(skip)]
    pub listed: Vec<i64>,
}
/// A row of PoE 2's area table (data/poe2/areas.json).
#[derive(Deserialize, Clone, Default)]
#[serde(default)]
pub struct Area2 { pub name: String, pub kind: String, pub level: i64, pub act: Option<i64>, pub waypoint: Option<bool> }

fn is_if(l: &str) -> bool { ["#ifdef", "#ifndef"].iter().any(|w| l.strip_prefix(w).is_some_and(word_ends)) }
fn word_ends(rest: &str) -> bool { !rest.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_') }
/// "{waypoint|P3_3}": goes to, or names, an interlude's area.
fn interlude_line(l: &str) -> bool {
    l.match_indices('{').any(|(i, _)| l[i + 1..].split_once('|').is_some_and(|(word, id)| {
        let n = id.strip_prefix(['P', 'p']).map_or(0, |r| r.bytes().take_while(u8::is_ascii_digit).count());
        !word.is_empty() && word_only(word) && n > 0 && id[1 + n..].starts_with('_')
    })) || section_act(l).is_some_and(|a| (20..30).contains(&a))
}
fn word_only(w: &str) -> bool { w.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') }
fn section_act(l: &str) -> Option<i64> {
    let t = l.strip_prefix("#section").filter(|t| t.starts_with(is_space))?;
    let t = trim_start(t).strip_prefix("Act").filter(|t| t.starts_with(is_space))?;
    let t = trim_start(t);
    t[..t.bytes().take_while(u8::is_ascii_digit).count()].parse().ok()
}
/// The route up to its first interlude, with any #ifdef left open closed.
fn before_interludes(route: &str) -> String {
    let lines: Vec<&str> = route.split('\n').collect();
    let Some(cut) = lines.iter().position(|l| interlude_line(l)) else { return route.into() };
    let mut kept = lines[..cut].to_vec();
    while kept.last().is_some_and(|l| is_if(l)) { kept.pop(); }
    // The step before them that only says how to do them.
    let step = kept.iter().rposition(|l| !l.starts_with('#')).unwrap_or(0);
    if kept[step..].iter().any(|l| l.to_lowercase().contains("interlude")) { kept.truncate(step) }
    let mut open = 0;
    for l in &kept { if is_if(l) { open += 1 } else if l.strip_prefix("#endif").is_some_and(word_ends) { open -= 1 } }
    for _ in 0..open { kept.push("#endif") }
    trim_end(&kept.join("\n")).to_owned() + "\n"
}
/// "G5_2" before "G5_10".
fn by_number(a: &str, b: &str) -> std::cmp::Ordering {
    let key = |s: &str| {
        let mut out: Vec<(u64, String)> = vec![];
        let mut rest = s;
        while !rest.is_empty() {
            let n = rest.bytes().take_while(u8::is_ascii_digit).count();
            let end = if n > 0 { n } else { rest.find(|c: char| c.is_ascii_digit()).unwrap_or(rest.len()) };
            out.push(if n > 0 { (rest[..n].parse().unwrap_or(u64::MAX), String::new()) } else { (0, rest[..end].to_lowercase()) });
            rest = &rest[end..];
        }
        out
    };
    key(a).cmp(&key(b)).then_with(|| a.cmp(b))
}

impl Guide2 {
    /// Acts the guide has no steps for yet get a plain list of their zones from the
    /// game's own table, and the interludes, gone since act 5 came, go. Zones the
    /// game added to the guide's acts are named, with no steps.
    pub fn with_zones(mut self, all: &IndexMap<String, Area2>) -> Guide2 {
        let guided: HashSet<i64> = self.route.split('\n').filter_map(section_act).collect();
        let late = |a: &Area2| a.act.filter(|n| *n >= 5 && !guided.contains(n));
        let mut acts: Vec<i64> = all.values().filter(|a| a.kind == "act").filter_map(late).collect();
        acts.sort_unstable();
        acts.dedup();
        if acts.is_empty() && !guided.contains(&5) { return self }
        if !guided.contains(&5) {
            self.areas.retain(|id, a| a.act <= 20 || all.contains_key(id));
            self.route = before_interludes(&self.route);
        }
        for (id, a) in all {
            let Some(act) = a.act.filter(|n| a.kind == "act" && !acts.contains(n) && !self.areas.contains_key(id)) else { continue };
            let town = format!("G{act}_town");
            let parent = self.areas.contains_key(&town).then_some(town);
            self.areas.insert(id.clone(), Area { name: a.name.clone(), act, level: a.level, town: false, waypoint: a.waypoint == Some(true), parent, crafts: vec![] });
        }
        if acts.is_empty() { return self }
        if !self.route.is_empty() && !self.route.ends_with('\n') { self.route.push('\n') }
        for act in &acts {
            let town = all.iter().filter(|(_, a)| a.kind == "town" && a.act == Some(*act)).max_by(|a, b| by_number(a.0, b.0));
            if let Some((id, a)) = town { self.areas.insert(id.clone(), Area { name: a.name.clone(), act: *act, level: a.level, town: true, waypoint: true, parent: None, crafts: vec![] }); }
            let mut zones: Vec<(&String, &Area2)> = all.iter().filter(|(_, a)| a.kind == "act" && a.act == Some(*act)).collect();
            zones.sort_by(|a, b| a.1.level.cmp(&b.1.level).then_with(|| by_number(a.0, b.0)));
            self.route += &format!("#section Act {act}\n");
            let mut named = HashSet::new();
            for (id, a) in zones {
                self.areas.insert(id.clone(), Area { name: a.name.clone(), act: *act, level: a.level, town: false, waypoint: a.waypoint == Some(true), parent: town.map(|t| t.0.clone()), crafts: vec![] });
                if named.insert(&a.name) { self.route += &format!("Enter {{enter|{id}}}\n#sub Area level {}\n", a.level) }
            }
        }
        self.listed = acts;
        self
    }
}
