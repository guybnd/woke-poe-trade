//! Real items of both games, one for each kind of item, press and edit, against what the last
//! Craft says of them (goldens/craft): each item, a script of presses and edits on it, and a sum
//! of all Craft says after each. When a sum differs: run this on the code as it was with
//! WOKE_CRAFT_KEEP=<folder>, then on yours with WOKE_CRAFT_FULL=<that folder>, and it says where.
//! Meant? Run yours with WOKE_CRAFT_KEEP=<another folder>, and its two .gz are the new goldens.
use serde_json::{Value, json};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use woke_core::{BaseType, Game, GameData, parse};
use woke_craft::actions::{Action, Group, Omen, action, actions, essence_action, omens, omens_of};
use woke_craft::anoint::{anoint_lines, refusal};
use woke_craft::colour::{Tone, text_parts};
use woke_craft::copy_text::takes_copy;
use woke_craft::corrupting::{With, held as held_corrupting, unique_blocks};
use woke_craft::data::Extras;
use woke_craft::divine::{divine_outcome, roll_rows};
use woke_craft::edits::*;
use woke_craft::emotions::{EmotionRow, GRADES, emotion_rows, emotion_sides};
use woke_craft::engine::{Mode, Outcome, essence_outcome, lines_of, outcome};
use woke_craft::focus::{Part, focus_of, lit_by};
use woke_craft::implicits::ImplicitRoll;
use woke_craft::item::{CraftItem, Gone, ItemMod, Mark, Rarity, game_class};
use woke_craft::numbers::{Numbers, stat_lines};
use woke_craft::pool::{CraftMod, Essence, Gen, ModFile, ModPool};
use woke_craft::rail::{grade_mark, grades, rail_for, short_name};
use woke_craft::read::{Base, read_copy};
use woke_craft::rolls::rolls;
use woke_craft::rows::*;
use woke_craft::runes::{Rune, RuneGroup, runes_for, socketables};
use woke_craft::setup::{CraftBase, Defence, craft_bases, craft_types};
use woke_craft::sim::{CorruptOutcome, CorruptShape, Extra, Pressed, Step, corrupt_shape, draw_reveal, press, press_essence, reforge, reveal, well_choices};
use woke_craft::weapon::Damage;
use woke_net::js;

fn sum(text: &str) -> String {
    let (mut a, mut b) = (0x811c9dc5u32, 0x01234567u32);
    for c in text.bytes() { a = (a ^ c as u32).wrapping_mul(0x01000193); b = (b ^ c as u32).wrapping_mul(0x01000193) }
    format!("{a:x}.{b:x}")
}
pub fn random(mut seed: i32) -> impl FnMut() -> f64 {
    move || {
        seed = seed.wrapping_add(0x6D2B79F5);
        let u = |x: i32, n: u32| ((x as u32) >> n) as i32;
        let mut t = (seed ^ u(seed, 15)).wrapping_mul(1 | seed);
        t = t.wrapping_add((t ^ u(t, 7)).wrapping_mul(61 | t)) ^ t;
        (t ^ u(t, 14)) as u32 as f64 / 4294967296.
    }
}

/// All it needs of an item text that was written down.
#[derive(serde::Deserialize)]
struct Copied { text: String }

pub struct World { pub game: Game, pub data: GameData, pub file: ModFile, pub extras: Extras, pub bases: Vec<CraftBase>, pub runes: Vec<BaseType> }
#[derive(Clone)]
pub struct Now { pub item: Arc<CraftItem>, pub base: Base, pub runes: Arc<Vec<Rune>>, pub emotions: Arc<Vec<EmotionRow>>, pub enchants: Arc<Vec<String>> }
impl World {
    pub fn load(game: Game) -> World {
        let public = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/public");
        let data = GameData::load(&public, game).unwrap();
        let file = ModFile::load(&public.join("data"), game).unwrap();
        let extras = Extras::load(&public.join("data"), game);
        assert_eq!(extras.missing, Vec::<String>::new());
        let items: Vec<BaseType> = data.items("", &[]).collect();
        let bases = craft_bases(&items, &file, &extras.stats);
        World { game, runes: socketables(&data), bases, data, file, extras }
    }
    pub fn read(&self, text: &str) -> Option<Result<Now, woke_craft::Str>> {
        let parsed = parse(&self.data, text).ok()?;
        Some(read_copy(text, &parsed, &self.file).map(|(item, base)| Now {
            runes: Arc::new(if self.game == Game::Poe2 { runes_for(&base.class, &self.runes) } else { vec![] }),
            emotions: Arc::new(self.extras.emotions.as_ref().map_or(vec![], |f| emotion_rows(f, &base.pool))),
            enchants: Arc::new(self.extras.enchants(game_class(&base.class), base.defences())),
            item: item.into(), base,
        }))
    }
    pub fn white(&self, name: &str) -> Option<Now> { self.read(&self.bases.iter().find(|b| b.name == name)?.copy(82))?.ok() }
}

struct Dump { at: HashMap<*const CraftMod, usize> }
fn bits(on: &[bool]) -> String { on.iter().map(|b| if *b { '1' } else { '0' }).collect() }
fn both<T>(f: impl Fn(Gen) -> T) -> Vec<T> { Gen::BOTH.into_iter().map(f).collect() }
impl Dump {
    fn new(pool: &ModPool) -> Dump { Dump { at: pool.all().enumerate().map(|(i, m)| (Arc::as_ptr(m), i)).collect() } }
    fn data(&self, m: &Arc<CraftMod>) -> Value { self.at.get(&Arc::as_ptr(m)).map_or_else(|| json!([&*m.text, m.level]), |i| json!(i)) }
    fn modifier(&self, m: &ItemMod) -> Value {
        json!([m.side as u8, &*m.name, m.tier, m.lines, m.tags, bits(&[m.fractured, m.crafted, m.desecrated, m.unrevealed, m.unique]), m.data.as_ref().map(|d| self.data(d)),
            m.veil.as_ref().map(|v| json!([v.lord, v.min_level])), m.mark.as_ref().map(|m| json!([match m.kind { Mark::Forge => "forge", Mark::Upgrade => "upgrade", Mark::Blood => "blood" }, m.grade, m.min_level, m.vial]))])
    }
    fn item(&self, i: &CraftItem) -> Value {
        json!([i.name, i.base, &*i.class, i.kind.as_deref(), i.rarity.word(), i.level, i.quality, bits(&[i.corrupted, i.mirrored, i.fractured]), i.mods.iter().map(|m| self.modifier(m)).collect::<Vec<_>>(),
            i.extra.filter(|x| x.prefix != 0 || x.suffix != 0).map(|x| [x.prefix, x.suffix]), i.cannot_roll.iter().map(|b| b.word()).collect::<Vec<_>>(), i.runes.iter().map(|r| &**r).collect::<Vec<_>>(), i.rune_lines, i.sockets, i.rune_sockets, i.implicits,
            i.enchant, i.enchant2, i.anoints, i.gone.map(|g| if g == Gone::Destroyed { "destroyed" } else { "replaced" }), i.before.as_ref().map(|b| self.item(b))])
    }
    fn outcome(&self, o: &Outcome) -> Value {
        if let Some(why) = &o.why { return json!(why) }
        json!([o.destructive, o.rarity.word(), match o.mode { Mode::Exact => "exact", Mode::Share => "share", Mode::None => "none" },
            both(|g| o.adds[g].iter().map(|l| json!([&*l.family, &*l.text, l.best, l.worst, l.chance, l.tiers.iter().map(|t| json!([self.data(&t.0), t.1])).collect::<Vec<_>>()])).collect::<Vec<_>>()),
            o.removes, o.forced.as_ref().map(|e| &*e.essence), o.unknown, o.notes, o.says])
    }
    fn row(&self, r: &ModRow) -> Value {
        let mark = |full| lock_mark(r, full).map(lock);
        json!([r.key, state(r.state), r.text, r.badge, r.why, r.chance, r.tiers.iter().map(|t| json!([self.data(&t.data), t.chance, bits(&[t.too_high, t.on_item, t.below_grade])])).collect::<Vec<_>>(), r.lord, r.data.as_ref().map(|d| self.data(d)),
            &*r.family, r.weight, r.range, r.on, r.unknown, r.lock.map(lock), r.need_level, r.open, lock_text(r, false), mark(false), lock_text(r, true), mark(true), tier_label(r)])
    }
    fn list(&self, rows: &[ModRow]) -> Value {
        let c = columns(rows.iter());
        json!([rows.iter().map(|r| self.row(r)).collect::<Vec<_>>(), [c.caret, c.tier, c.odds], (0..rows.len()).map(|i| clashes(rows, i)).collect::<Vec<_>>(), side_chance(rows)])
    }
}
fn state(s: State) -> &'static str { match s { State::On => "on", State::Can => "can", State::Special => "special", State::Blocked => "blocked" } }
fn lock(l: Lock) -> &'static str { match l { Lock::Full => "full", Lock::Group => "group", Lock::Level => "level", Lock::Grade => "grade", Lock::Other => "other" } }
fn part(p: &Part) -> String {
    match p { Part::Implicits => "imp".into(), Part::Essences => "ess".into(), Part::Emotions => "emo".into(), Part::Mods(g, s) => format!("m|{}|{}", g.word(), state(*s)), Part::Full(g) => format!("m|{}|full", g.word()), Part::Bones(g) => format!("b|{}", g.word()), Part::Blood => "x|suffix|blood".into(), p => panic!("{p:?}") }
}
fn parts(l: &[Part]) -> Vec<String> { let mut l: Vec<String> = l.iter().map(part).collect(); l.sort(); l }
fn numbers(n: &Numbers) -> Value {
    json!({ "weapon": n.weapon.as_ref().map(|w| {
        let damage: serde_json::Map<String, Value> = Damage::ALL.into_iter().filter_map(|d| Some((d.name().to_lowercase(), json!(w.damage[d as usize]?)))).collect();
        json!({ "damage": damage, "crit": w.crit, "aps": w.aps, "pdps": w.pdps, "edps": w.edps, "cdps": w.cdps, "dps": w.dps, "aug": { "physical": w.changed[0], "crit": w.changed[1], "aps": w.changed[2] } })
    }), "defence": n.defence.map(|d| json!({ "ar": d[0], "ev": d[1], "es": d[2] })) })
}
fn corrupted(o: &CorruptOutcome) -> Value { json!([o.id, o.label, o.list, o.chances, o.chance]) }
fn tone(t: Tone) -> &'static str {
    match t { Tone::Number => "num", Tone::Range => "range", Tone::Physical => "physical", Tone::Fire => "fire", Tone::Cold => "cold", Tone::Lightning => "lightning", Tone::Chaos => "chaos", Tone::Elemental => "elemental", Tone::Life => "life", Tone::Mana => "mana", Tone::Shield => "es", Tone::Defence => "defence", Tone::Speed => "speed", Tone::Crit => "crit", Tone::Attribute => "attribute", Tone::Rarity => "rarity" }
}

struct Corrupting { shape: CorruptShape, implicits: Vec<ImplicitRoll> }
fn corrupting(w: &World, n: &Now) -> Corrupting {
    let i = &n.item;
    Corrupting { shape: corrupt_shape(i, !n.runes.is_empty(), w.extras.special.as_ref()), implicits: w.extras.implicits.as_ref().map_or(vec![], |f| f.of(&i.class, i.level)) }
}
struct Held<'a> { action: Action, omens: Vec<Omen>, essence: Option<&'a Essence> }

fn look(w: &World, n: &Now, held: Option<&Held>, all: bool) -> Value {
    let (i, pool) = (&*n.item, &*n.base.pool);
    let d = Dump::new(pool);
    let o = held.map(|h| match h.essence { Some(e) => essence_outcome(i, pool, e, &h.action, &h.omens), None => outcome(i, pool, &h.action, &h.omens) });
    let lists = both(|g| mod_rows(i, pool, g, o.as_ref()));
    let lines = stat_lines(i, &n.runes, None);
    let rail = rail_for(i, actions(w.game));
    let c = corrupting(w, n);
    let with = With { chances: &[], does: None, enchants: &n.enchants, shape: &c.shape, special: w.extras.special.as_ref(), implicits: &c.implicits };
    let rows = |l: &[ModRow]| l.iter().map(|r| d.row(r)).collect::<Vec<_>>();
    let mut out = vec![
        json!(lists.iter().map(|l| d.list(l)).collect::<Vec<_>>()),
        json!(both(|g| rows(&bone_rows(i, pool, g)))),
        json!(both(|g| pool_rows(i, pool, g).iter().map(|p| json!([&*p.0, rows(&p.1)])).collect::<Vec<_>>())),
        json!(o.as_ref().map(|o| d.outcome(o))),
        json!(held.map(|h| {
            let o = o.as_ref().unwrap();
            let lit = lit_by(&h.action, h.essence, Some(o));
            json!([parts(&lit), focus_of(i, o, &lit, |g| g == Gen::Prefix || h.omens.is_empty()).map(|p| parts(&p))])
        })),
        json!(rail.iter().map(|a| &*a.id).collect::<Vec<_>>()),
        json!([lines, numbers(&n.base.numbers.with(i, &lines)), n.base.numbers.totals(i, &n.runes).iter().map(|t| json!({ "key": t.key, "label": t.label, "value": t.value })).collect::<Vec<_>>(),
            roll_rows(i, None).iter().map(|r| json!([format!("{}|{}", r.at.0, r.at.1), r.text, r.tier, r.unique, r.values.iter().map(|v| [v.now, v.lo, v.hi, v.place()]).collect::<Vec<_>>()])).collect::<Vec<_>>()]),
        Value::Array(vec![json!((i.rarity == Rarity::Unique).then(|| unique_blocks(i, &with).iter().map(|b| json!([b.currency, b.badge, b.note, b.outcomes.iter().map(corrupted).collect::<Vec<_>>()])).collect::<Vec<_>>())), {
            let h = held_corrupting(held.map(|h| h.action.op), i, &with);
            json!([h.outcomes.iter().map(corrupted).collect::<Vec<_>>(), h.badge, h.each, h.why, h.what])
        }]),
    ];
    if all {
        out.extend([
            json!(rail.iter().flat_map(|a| grades(a, actions(w.game))).map(|a| json!([&*a.id, d.outcome(&outcome(i, pool, a, &[]))])).collect::<Vec<_>>()),
            json!(pool.essences.iter().map(|e| d.outcome(&essence_outcome(i, pool, e, &essence_action(e, w.game), &[]))).collect::<Vec<_>>()),
            json!(lists.iter().flatten().filter(|r| r.key.contains("|essence|")).map(|r| json!([essences_for(&r.key, pool).iter().map(|e| &*e.essence).collect::<Vec<_>>(), essence_row_open(i, pool, &r.key)])).collect::<Vec<_>>()),
            json!(divine_outcome(i, |x| n.base.numbers.totals(x, &n.runes), &mut random(5), 60, None).iter().map(|s| json!({ "key": s.key, "label": s.label, "now": s.now, "worst": s.worst, "best": s.best, "typical": s.typical, "beat": s.beat })).collect::<Vec<_>>()),
            json!(i.mods.iter().flat_map(|m| &m.lines).map(|l| json!([text_parts(l).iter().map(|p| json!([p.0, p.1.map(tone)])).collect::<Vec<_>>(), rolls(l).iter().map(|r| [r.now, r.lo, r.hi, r.step, r.stepped(true), r.stepped(false)]).collect::<Vec<_>>()])).collect::<Vec<_>>()),
            json!(refusal(i)),
        ]);
    }
    json!(out)
}

fn apply(w: &World, n: &Now, op: &[Value]) -> Option<(Step, Now)> {
    let i = &*n.item;
    let pool = &*n.base.pool;
    let mut rnd = random(op[1].as_i64().unwrap() as i32);
    let rnd = &mut rnd;
    let num = |k: usize| op[k].as_i64().unwrap_or(-1) as i32;
    let at = |k: usize| usize::try_from(num(k)).unwrap_or(usize::MAX);
    let word = |k: usize| op[k].as_str().unwrap_or("");
    let vaaled = n.base.copy.contains("{ Corruption Implicit");
    let own = |base: &str| w.bases.iter().find(|b| vaaled && b.name == base).map(|b| b.implicits.clone());
    let named = |k: usize| -> Vec<Omen> { let on = op[k].as_array().unwrap(); omens(w.game).iter().filter(|o| on.iter().any(|x| x == o.name)).cloned().collect() };
    let rarity = |k: usize| match word(k) { "normal" => Rarity::Normal, "magic" => Rarity::Magic, _ => Rarity::Rare };
    let step = |p: Pressed, label: &str| Step { item: p.item.into(), label: label.into(), note: p.note, odds: p.odds, used: None, uses: vec![], cost: vec![], roll: None };
    let mut now = n.clone();
    let all = |k: usize| pool.all().nth(at(k)).cloned();
    let got = match op[0].as_str().unwrap() {
        "press" => {
            let a = action(w.game, word(2)).unwrap();
            let c = corrupting(w, n);
            let base = if i.rarity == Rarity::Unique { w.white(&i.base) } else { None };
            let extra = Extra { chances: &[], corruptions: &n.enchants, implicits: &c.implicits, shape: c.shape, special: w.extras.special.as_ref(), target: Some(at(4)).filter(|t| *t < i.mods.len()), white: base.as_ref().map(|b| (&*b.item, &*b.base.pool)), made: None };
            step(press(i, pool, a, &named(3), rnd, &extra)?, &a.name)
        }
        "essence" => { let e = &pool.essences[at(2)]; step(press_essence(i, pool, e, &essence_action(e, w.game), &named(3), rnd)?, &e.essence) }
        "emotion" => { let e = n.emotions[at(2)].held(match word(3) { "prefix" => Some(Gen::Prefix), "suffix" => Some(Gen::Suffix), _ => None })?; step(press_essence(i, pool, &e, &essence_action(&e, w.game), &[], rnd)?, &e.essence) }
        "reforge" => step(reforge(i, pool, w.extras.forge.as_ref(), rnd)?, "Reforge"),
        "reveal" => {
            let v = i.mods.iter().position(|m| m.unrevealed)?;
            let three = draw_reveal(well_choices(i, pool, v), pool, rnd);
            step(Pressed { item: reveal(i, v, three.last()?, rnd), note: three.iter().map(|m| &*m.text).collect::<Vec<_>>().join("|"), odds: String::new() }, "Reveal")
        }
        "mod" => {
            if i.mods.get(at(2)).is_none_or(|m| m.unrevealed) { return None }
            let how = match word(3) { "remove" => ModEdit::Remove, "fracture" => ModEdit::Fracture, "reroll" => ModEdit::Reroll, "max" => ModEdit::Best, _ => ModEdit::Tier(all(4)?) };
            mod_step(i, at(2), &how, rnd)
        }
        "remove" => { i.mods.get(at(2))?; remove_step(i, at(2)) }
        "add" => add_step(i, &all(2)?, rnd, Comes { fractured: word(3) == "fractured", desecrated: word(3) == "desecrated", ..Comes::default() }),
        "rarity" => rarity_step(i, rarity(2)),
        "white" => white_step(i, op[2] == true),
        "level" => level_step(i, i.level, num(2), pool),
        "quality" => quality_step(i, i.quality, num(2)),
        "uncorrupt" => { if !i.corrupted { return None } uncorrupt_step(i, own(&i.base).as_ref()) }
        "reset" => {
            let clean = if i.rarity == Rarity::Unique { now = w.white(&i.base)?; now.item.clone() } else { uncorrupted(i, own(&i.base).as_ref()).into() };
            reset_step(i, &clean, rarity(2))
        }
        "socket" => socket_step(i, 1),
        "rune" => rune_step(i, n.runes.get(at(2))?),
        "unsocket" => { let last = i.runes.last()?; unsocket_step(i, i.runes.len() - 1, n.runes.iter().find(|r| r.name == *last)) }
        "empty" => { if i.rune_lines.is_empty() { return None } empty_sockets_step(i) }
        "roll" => { i.mods.get(at(2))?.lines.get(at(3)).filter(|l| !l.is_empty())?; roll_step(i, at(2), at(3), at(4), op[5].as_f64().unwrap(), None)? }
        "base" => { now = w.white(word(2))?; base_step(i, &now.item, &now.base.pool, own(word(2)).as_ref()) }
        x => panic!("{x}"),
    };
    now.item = got.item.clone();
    Some((got, now))
}

/// Whole answers, a file for each: those kept of the code as it was, and where to keep this one's.
struct Full { was: Option<PathBuf>, keep: Option<PathBuf> }
impl Full {
    fn new(name: &str) -> Full {
        let at = |v: &str| std::env::var_os(v).map(|d| Path::new(&d).join(name));
        let full = Full { was: at("WOKE_CRAFT_FULL"), keep: at("WOKE_CRAFT_KEEP") };
        if let Some(k) = &full.keep { std::fs::create_dir_all(k).unwrap() }
        full
    }
    /// `want`: the sum it had, changed for the one it has when this run keeps its own.
    fn check(&self, what: &str, got: &Value, want: &mut Value, line: usize) -> Result<(), String> {
        let text = js::json(got);
        let now = sum(&text);
        if let Some(k) = &self.keep {
            std::fs::write(k.join(format!("{line}.json")), &text).unwrap();
            *want = json!(now);
        }
        if *want == json!(now) { return Ok(()) }
        let Some(dir) = &self.was else { return Err(format!("{what}: another sum")) };
        let whole: Value = serde_json::from_slice(&std::fs::read(dir.join(format!("{line}.json"))).unwrap()).unwrap();
        Err(format!("{what}{}", differ(&serde_json::from_str(&text).unwrap(), &whole)))
    }
}
fn differ(a: &Value, b: &Value) -> String {
    match (a, b) {
        (Value::Array(x), Value::Array(y)) if x.len() == y.len() => x.iter().zip(y).enumerate().find(|(_, (a, b))| a != b).map_or(" the same?".into(), |(i, (a, b))| format!("[{i}]{}", differ(a, b))),
        (Value::Object(x), Value::Object(y)) if x.len() == y.len() => x.iter().find(|(k, v)| y.get(*k) != Some(v)).map_or(" another order".into(), |(k, v)| format!(".{k}{}", differ(v, y.get(k).unwrap_or(&Value::Null)))),
        _ => { let cut = |v: &Value| v.to_string().chars().take(700).collect::<String>(); format!("\n   got {}\n  want {}", cut(a), cut(b)) }
    }
}

fn run(game: Game) {
    let name = if game == Game::Poe2 { "craft-poe2" } else { "craft-poe1" };
    let read = |name: &str| BufReader::new(flate2::read::GzDecoder::new(std::fs::File::open(Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../goldens/{name}.ndjson.gz"))).unwrap())).lines().map(Result::unwrap).collect::<Vec<_>>();
    let w = World::load(game);
    let full = Full::new(name);
    let mut lines: Vec<Value> = read(&format!("craft/{name}")).iter().map(|l| serde_json::from_str(l).unwrap()).collect();
    let mut wrong = vec![];
    let kinds = lines[0]["kinds"].clone();
    for (k, h) in lines[0]["heads"].as_array_mut().unwrap().iter_mut().enumerate() {
        let got = heads(&w, h[0].as_str().unwrap(), &kinds);
        let at = h[2].as_u64().unwrap() as usize;
        if let Err(e) = full.check(&format!("{name} {}", ["bases", "types", "actions", "omens", "runes", "pools"][k]), &got, &mut h[1], at) { wrong.push(e) }
    }
    let copies: Vec<Value> = read(&format!("parser-{}", if game == Game::Poe2 { "poe2" } else { "poe1" })).iter().skip(1).map(|l| { let t = serde_json::from_str::<Copied>(l).unwrap().text; json!([takes_copy(game, &t), anoint_lines(&t)]) }).collect();
    if sum(&js::json(&json!(copies))) != lines[0]["copies"] { wrong.push(format!("{name}: which copies it takes")) }
    let count = lines.len();
    let left = std::sync::Mutex::new(lines.iter_mut().skip(1));
    let bad = std::sync::Mutex::new(wrong);
    let steps = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| for _ in 0..4 { s.spawn(|| loop {
        let Some(l) = left.lock().unwrap().next() else { break };
        if let Err(e) = item(&w, l, &full, &steps) { bad.lock().unwrap().push(format!("{} {e}", l["id"])) }
    }); });
    let wrong = bad.into_inner().unwrap();
    assert!(wrong.is_empty(), "{} of {} differ:\n{}", wrong.len(), count, wrong.iter().take(12).cloned().collect::<Vec<_>>().join("\n"));
    if let Some(k) = &full.keep {
        let mut to = flate2::write::GzEncoder::new(std::fs::File::create(k.with_extension("ndjson.gz")).unwrap(), flate2::Compression::best());
        for l in &lines { writeln!(to, "{l}").unwrap() }
        to.finish().unwrap();
    }
    println!("{name}: {} items, {} steps", count - 1, steps.into_inner());
}
fn item(w: &World, l: &mut Value, full: &Full, steps: &std::sync::atomic::AtomicUsize) -> Result<(), String> {
    let got = w.read(l["text"].as_str().unwrap()).ok_or("can't be read")?;
    if let Some(class) = l.get("none") { return match got { Err(c) if *c == *class.as_str().unwrap() => Ok(()), Err(c) => Err(format!("no list for {c}")), Ok(_) => Err("has a list".into()) } }
    let mut now = got.map_err(|c| format!("no list for {c}"))?;
    let at = l["at"].as_u64().unwrap() as usize;
    let d = Dump::new(&now.base.pool);
    let n = &now.base.numbers;
    let weapon = n.weapon.as_ref().map(|w| json!({ "base": { "ph": [w.base.hit.0, w.base.hit.1], "at": w.base.attack, "cr": w.base.crit }, "quality": w.quality, "fixed": w.fixed, "own": w.own }));
    let defence = n.defence.as_ref().map(|d| json!({ "base": { "ar": d.base[0], "ev": d.base[1], "es": d.base[2] }, "quality": d.quality, "has": (["ar", "ev", "es"].iter().zip(d.has).filter(|x| x.1).map(|x| x.0).collect::<Vec<_>>()), "fixed": d.fixed }));
    full.check("read", &json!([d.item(&now.item), weapon, defence, numbers(&n.bare()), look(w, &now, None, true)]), &mut l["start"], at)?;
    for (k, s) in l["steps"].as_array_mut().unwrap().iter_mut().enumerate() {
        let what = format!("step {k} {}", s[0]);
        steps.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let Some((step, next)) = apply(w, &now, s[0].as_array().unwrap()) else {
            // One it doesn't take has its sum in the place of what is held.
            if full.keep.is_some() && s[1].as_str().is_none() { *s = json!([s[0], null]) }
            full.check(&what, &Value::Null, &mut s[1], at + 1 + k)?;
            continue;
        };
        now = next;
        let pool = now.base.pool.clone();
        let held = s[1].as_array().map(|h| match h[0].as_str() {
            Some(id) => Held { action: action(w.game, id).unwrap().clone(), omens: omens(w.game).iter().filter(|o| h[1][0] == o.name).cloned().collect(), essence: None },
            None => { let e = &pool.essences[h[0].as_u64().unwrap() as usize]; Held { action: essence_action(e, w.game), omens: vec![], essence: Some(e) } }
        });
        if s[2].is_null() {
            if full.keep.is_none() { return Err(format!("{what}: takes it, and shouldn't: {}", step.note)) }
            *s = json!([s[0], null, null]);
        }
        let got = json!([step.label, step.note, step.odds, step.used.as_deref(), Dump::new(&pool).item(&now.item), look(w, &now, held.as_ref(), k % 8 == 0)]);
        let what = format!("{what} held {}", s[1]);
        full.check(&what, &got, &mut s[2], at + 1 + k)?;
    }
    Ok(())
}

fn heads(w: &World, what: &str, kinds: &Value) -> Value {
    let mut classes: Vec<&str> = vec![];
    for b in &w.bases { if !classes.contains(&b.class.as_str()) { classes.push(&b.class) } }
    match what {
        "bases" => json!(w.bases.iter().map(|b| json!([b.name, b.category, b.class, b.props, b.defences.iter().map(|d| match d { Defence::Armour => "ar", Defence::Evasion => "ev", Defence::Shield => "es", Defence::Ward => "ward" }).collect::<Vec<_>>(), b.stats, b.level,
            b.weapon.as_ref().map(|w| json!({ "min": w.hit.0, "max": w.hit.1, "aps": w.aps, "crit": w.crit, "dps": w.dps, "ele": w.ele.iter().map(|e| json!({ "type": e.0, "min": e.1, "max": e.2 })).collect::<Vec<_>>(), "edps": w.edps })), b.implicits, b.rank, b.copy(71)])).collect::<Vec<_>>()),
        "types" => json!(craft_types(w.game, &w.bases).iter().map(|(g, t)| json!({ "group": g, "types": t.iter().map(|t| json!({ "category": t.category, "label": t.label, "count": t.count, "icon": t.icon })).collect::<Vec<_>>() })).collect::<Vec<_>>()),
        "actions" => json!(actions(w.game).iter().map(|a| json!([&*a.id, &*a.name, &*a.text, grade_mark(a), short_name(a), match a.group { Group::Basic => "basic", Group::Other => "other", Group::Bone => "bone", Group::Craft => "craft", Group::Forge => "forge" }, omens_of(a).map(|o| o.name).collect::<Vec<_>>(), classes.iter().filter(|c| a.classes.is_some_and(|x| x.takes(c))).collect::<Vec<_>>()])).collect::<Vec<_>>()),
        "omens" => json!(omens(w.game).iter().map(|o| [o.name, o.text]).collect::<Vec<_>>()),
        "runes" => if w.game == Game::Poe1 { json!([]) } else { json!(classes.iter().map(|c| json!([c, runes_for(c, &w.runes).iter().map(|r| {
            let mut to: Vec<_> = r.effect.transform.iter().collect();
            to.sort();
            json!([&*r.name, match r.group { RuneGroup::Special => "special", RuneGroup::Legacy => "legacy", RuneGroup::Rune => "rune", RuneGroup::Named => "named", RuneGroup::Core => "core", RuneGroup::Other => "other" }, r.lines, r.craft_only(), r.effect.extra.map(|x| [x.prefix, x.suffix]), to, r.effect.unlocks.as_deref()])
        }).collect::<Vec<_>>()])).collect::<Vec<_>>()) },
        "pools" => json!(kinds.as_array().unwrap().iter().map(|k| {
            let p = ModPool::new(k.as_str().unwrap(), &w.file);
            let lines = lines_of(p.mods.iter().map(|m| (m, None)));
            let refs: Vec<&Essence> = p.essences.iter().collect();
            let grid = essence_grid(&refs, &p.essences);
            let name = |e: &&Essence| e.essence.to_string();
            let emotions = w.extras.emotions.as_ref().map_or(vec![], |f| emotion_rows(f, &p));
            json!([k, p.mods.iter().map(|m| json!([&*m.name, m.side as u8, &*m.family, m.level, m.weight, m.guessed, m.tier, m.tiers, m.attack, m.caster])).collect::<Vec<_>>(), both(|g| lines[g].iter().map(|l| json!([&*l.family, &*l.text, l.best, l.worst])).collect::<Vec<_>>()),
                p.essences.iter().map(|e| json!([&*e.essence, e.side.word(), &*e.family, e.level, &*e.text, e.alloy, e.sides.iter().map(|s| s.word()).collect::<Vec<_>>(), &*essence_action(e, w.game).text])).collect::<Vec<_>>(),
                [json!(grid.heads), json!(grid.rows.iter().map(|r| json!([r.kind, r.side.word(), r.cells.iter().map(|c| c.as_ref().map(name)).collect::<Vec<_>>()])).collect::<Vec<_>>()), json!(grid.single.iter().map(name).collect::<Vec<_>>()), json!(grid.single_name), json!(grid.alloys.iter().map(name).collect::<Vec<_>>())],
                emotions.iter().map(|e| json!([&*e.name, GRADES[e.grade], e.adds.iter().map(|a| { let m = a.emotion.as_ref().unwrap(); json!([a.side.word(), &*a.family, &*a.text, &*m.name, m.fractured]) }).collect::<Vec<_>>()])).collect::<Vec<_>>(),
                emotion_sides(&emotions).iter().map(|s| json!([s.0.map(Gen::word), s.1.iter().map(|r| json!([&*r.name, r.adds.iter().map(|a| &*a.text).collect::<Vec<_>>()])).collect::<Vec<_>>()])).collect::<Vec<_>>()])
        }).collect::<Vec<_>>()),
        x => panic!("{x}"),
    }
}

#[test]
fn poe1() { run(Game::Poe1) }
#[test]
fn poe2() { run(Game::Poe2) }
