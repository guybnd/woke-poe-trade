//! Turns raw listings into a verdict: which to trust, a fair price range and a
//! price to list at.

use crate::js;
use crate::prices::book::{PriceBook, Query};
use crate::prices::units::Rates;
use crate::trade::listing::{AccountStatus, Listing};
use serde::Serialize;
use std::collections::{HashMap, HashSet};

/// The middle value, the mean of the two middle ones for an even count; NaN for none.
pub fn median(values: &[f64]) -> f64 {
    if values.is_empty() {
        return f64::NAN;
    }
    let mut s = values.to_vec();
    s.sort_by(f64::total_cmp);
    let mid = s.len() / 2;
    if s.len() % 2 == 1 { s[mid] } else { (s[mid - 1] + s[mid]) / 2.0 }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum DropReason {
    Currency,
    Mine,
    Stale,
    Fixer,
    Underbuy,
    Wall,
    Dump,
}

impl DropReason {
    pub fn label(self) -> &'static str {
        match self {
            Self::Currency => "priced in a currency we can not convert",
            Self::Mine => "your own listing",
            Self::Stale => "seller offline and listing older than 3 days",
            Self::Fixer => "far below the next listings, likely bait from a price fixer",
            Self::Underbuy => "whisper only, far under what instant buyouts ask, likely bait from a price fixer",
            Self::Wall => "one seller listing many copies far under everyone else, a classic price-fixing wall",
            Self::Dump => "one of several cheap listings that all appeared in the last hour, likely a price-fixing dump",
        }
    }
    /// The short tag on a row, for the reasons that point at price fixing.
    pub fn tag(self) -> Option<&'static str> {
        match self {
            Self::Fixer | Self::Underbuy => Some("bait"),
            Self::Wall => Some("wall"),
            Self::Dump => Some("dump"),
            Self::Stale => Some("ghost"),
            Self::Currency | Self::Mine => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum FixRisk {
    None,
    Low,
    Medium,
    High,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SignalKind {
    Bait,
    Wall,
    Dump,
    Thin,
    Old,
    NoRate,
    Snipe,
    OneSeller,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Signal {
    pub kind: SignalKind,
    pub text: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Confidence {
    High,
    Medium,
    Low,
    None,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Kept {
    pub id: String,
    pub chaos: f64,
    pub weight: f64,
    pub instant: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Range {
    pub low: f64,
    pub fair: f64,
    pub high: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Suggest {
    /// Just under the floor.
    pub fast: f64,
    pub patient: f64,
}

/// Every price is in chaos.
#[derive(Clone, Debug, Serialize)]
pub struct Insight {
    /// The listings behind the range, cheapest first.
    pub kept: Vec<Kept>,
    pub dropped: HashMap<String, DropReason>,
    /// Every listing that could be valued, kept or not.
    pub prices: HashMap<String, f64>,
    /// Nobody pays more: the cheapest instant buyout, or the fair price if higher.
    pub ceiling: Option<f64>,
    pub range: Option<Range>,
    /// The cheapest listing that isn't far under the rest.
    pub floor: Option<f64>,
    /// The cheapest instant buyout from the floor up; leads the verdict when listings are thin.
    pub buyout: Option<f64>,
    pub suggest: Option<Suggest>,
    pub confidence: Confidence,
    /// How likely the cheap end is fake.
    pub risk: FixRisk,
    pub signals: Vec<Signal>,
}

/// What an amount of each currency is worth. For a league that isn't
/// poe.ninja's there are no rates, and only chaos has a value.
#[derive(Clone, Debug, Default)]
pub struct Worth {
    pub rates: Rates,
    /// Chaos value of the other currencies, by trade id.
    pub other: HashMap<String, f64>,
}

const NINJA_CURRENCY: [(&str, &str); 9] = [
    ("exalted", "Exalted Orb"),
    ("alch", "Orb of Alchemy"),
    ("fusing", "Orb of Fusing"),
    ("chrome", "Chromatic Orb"),
    ("gcp", "Gemcutter's Prism"),
    ("vaal", "Vaal Orb"),
    ("regal", "Regal Orb"),
    ("annul", "Orb of Annulment"),
    ("mirror", "Mirror of Kalandra"),
];
const POE2_NINJA_CURRENCY: [(&str, &str); 16] = [
    ("transmute", "Orb of Transmutation"),
    ("greater-orb-of-transmutation", "Greater Orb of Transmutation"),
    ("perfect-orb-of-transmutation", "Perfect Orb of Transmutation"),
    ("aug", "Orb of Augmentation"),
    ("greater-orb-of-augmentation", "Greater Orb of Augmentation"),
    ("perfect-orb-of-augmentation", "Perfect Orb of Augmentation"),
    ("chance", "Orb of Chance"),
    ("greater-chaos-orb", "Greater Chaos Orb"),
    ("perfect-chaos-orb", "Perfect Chaos Orb"),
    ("greater-regal-orb", "Greater Regal Orb"),
    ("perfect-regal-orb", "Perfect Regal Orb"),
    ("greater-exalted-orb", "Greater Exalted Orb"),
    ("perfect-exalted-orb", "Perfect Exalted Orb"),
    ("artificers", "Artificer's Orb"),
    ("bauble", "Glassblower's Bauble"),
    ("fracturing-orb", "Fracturing Orb"),
];

impl Worth {
    /// The rates of `book`, when the listings are from its league.
    pub fn from_book(book: &PriceBook, pick: crate::prices::units::PriceUnit, league: &str) -> Worth {
        if book.league != league {
            // The unit itself stays: exalts are still PoE 2's small unit.
            return Worth { rates: Rates { divine: None, ..book.rates(pick) }, other: HashMap::new() };
        }
        let mut other = HashMap::new();
        if book.divine.is_some() {
            let poe2: &[_] = if book.poe2 { &POE2_NINJA_CURRENCY } else { &[] };
            for (id, name) in NINJA_CURRENCY.iter().chain(poe2) {
                if let Some(f) = book.find(&Query::item(name)).filter(|f| f.row.chaos > 0.0) {
                    other.insert(id.to_string(), f.row.chaos);
                }
            }
        }
        Worth { rates: book.rates(pick), other }
    }

    fn divine(&self) -> Option<f64> {
        self.rates.divine.filter(|d| *d != 0.0)
    }

    pub fn chaos(&self, amount: f64, currency: &str) -> Option<f64> {
        if !(amount > 0.0) {
            return None;
        }
        let rate = match currency {
            "chaos" => return Some(amount),
            "divine" => self.divine(),
            _ => self.other.get(currency).copied().filter(|r| *r != 0.0),
        };
        rate.map(|r| amount * r)
    }

    pub fn listing(&self, l: &Listing) -> Option<f64> {
        self.chaos(l.price_amount, &l.price_currency)
    }

    /// "≈ 40 c" beside a price listed in another unit than the player's.
    pub fn your_unit(&self, amount: f64, currency: &str) -> Option<String> {
        let text = self.rates.price(self.chaos(amount, currency)?);
        let listed = match currency {
            "chaos" => "c",
            "divine" => "div",
            "exalted" => "ex",
            _ => "",
        };
        (text.rsplit(' ').next() != Some(listed)).then(|| format!("≈ {text}"))
    }
}

/// The one currency every priced listing asks in, when none can be valued.
pub fn one_unvalued_currency<'a>(listings: &'a [Listing], worth: &Worth) -> Option<&'a str> {
    let mut currency = None;
    for l in listings.iter().filter(|l| !l.is_mine && l.price_amount > 0.0) {
        if worth.listing(l).is_some() || currency.is_some_and(|c| c != l.price_currency) {
            return None;
        }
        currency = Some(l.price_currency.as_str());
    }
    currency
}

const HOUR: f64 = 3_600_000.0;
const DAY: f64 = 24.0 * HOUR;
const BUYOUT_NEAR_FAIR: f64 = 1.35;
const STALE: f64 = 3.0 * DAY;
/// Listings still up after this long aren't selling at their price.
const OLD: f64 = 7.0 * DAY;
pub(super) const WINDOW: usize = 6;
const FIXER_RATIO: f64 = 0.5;
const THIN_FIXER_RATIO: f64 = 0.25;
/// A whisper listing under this share of the cheapest instant buyout is bait:
/// anyone can buy the buyouts now, so a real seller asks about that.
const UNDER_BUYOUT_RATIO: f64 = 0.6;
const UNDER_BUYOUT_SELLERS: usize = 2;
const MAX_ROWS_PER_SELLER: u32 = 2;
const MAX_BELOW_FLOOR: usize = 2;
const SNIPE_MIN_SAVING: f64 = 5.0;
const WALL_RATIO: f64 = 0.7;
const WALL_COPIES: u32 = 3;
const DUMP_AGE: f64 = HOUR;
const DUMP_RATIO: f64 = 0.5;
const DUMP_MIN: usize = 2;

/// The listing's age; NaN when its time can't be read.
fn age_of(l: &Listing, now: f64) -> Option<f64> {
    l.indexed_at.as_deref().filter(|t| !t.is_empty()).map(|t| now - js::date_parse(t).unwrap_or(f64::NAN))
}

/// How much a listing says about the real price: sellers online with fresh
/// listings are the ones trading.
pub fn listing_weight(l: &Listing, now: f64) -> f64 {
    let w = match l.account_status {
        AccountStatus::Online => 1.0,
        AccountStatus::Afk => 0.7,
        AccountStatus::Offline => 0.4,
    };
    match age_of(l, now) {
        Some(age) if age > 7.0 * DAY => w * 0.6,
        Some(age) if age > DAY => w * 0.8,
        _ => w,
    }
}

/// The median where each row counts by its weight; rows are sorted by price.
fn weighted_median(rows: &[&Row]) -> f64 {
    let total: f64 = rows.iter().map(|r| r.weight).sum();
    if !(total > 0.0) {
        return median(&rows.iter().map(|r| r.chaos).collect::<Vec<_>>());
    }
    let mut acc = 0.0;
    for r in rows {
        acc += r.weight;
        if acc >= total / 2.0 {
            return r.chaos;
        }
    }
    rows.last().map_or(f64::NAN, |r| r.chaos)
}

/// `instant`: anyone can buy it without the seller's say, a real offer at that
/// price, so it can't be bait, a wall or a dump.
struct Row<'a> {
    id: &'a str,
    chaos: f64,
    weight: f64,
    account: &'a str,
    copies: u32,
    age: Option<f64>,
    instant: bool,
}

type Dropped = HashMap<String, DropReason>;

fn first_prices<'a>(rows: impl Iterator<Item = &'a Row<'a>>) -> Vec<f64> {
    rows.take(WINDOW).map(|r| r.chaos).collect()
}

/// Rows of the table (each with how many listings it stands for) to a verdict.
pub fn build(listings: &[Listing], times: impl Fn(&Listing) -> u32, worth: &Worth, now: f64) -> Insight {
    let mut dropped = Dropped::new();
    let mut prices = HashMap::new();
    let mut kept: Vec<Row> = vec![];
    // All in one currency without a rate is still one market: the rows show as
    // they are, only the estimate is missing.
    let unvalued = one_unvalued_currency(listings, worth);

    for l in listings {
        if l.is_mine {
            dropped.insert(l.id.clone(), DropReason::Mine);
            continue;
        }
        let Some(chaos) = worth.listing(l) else {
            if unvalued.is_none() {
                dropped.insert(l.id.clone(), DropReason::Currency);
            }
            continue;
        };
        prices.insert(l.id.clone(), chaos);
        let age = age_of(l, now);
        if l.account_status == AccountStatus::Offline && !l.has_fee && age.is_some_and(|a| a > STALE) {
            dropped.insert(l.id.clone(), DropReason::Stale);
            continue;
        }
        kept.push(Row {
            id: &l.id,
            chaos,
            weight: listing_weight(l, now),
            account: &l.account_name,
            copies: times(l),
            age: age.filter(|a| a.is_finite()),
            instant: l.has_fee,
        });
    }
    kept.sort_by(|a, b| a.chaos.total_cmp(&b.chaos));
    drop_walls(&mut kept, &mut dropped);
    drop_dumps(&mut kept, &mut dropped);

    // Bait at the bottom: less than half of what the next few ask is almost never real.
    let thin_market = kept.len() == 3;
    while kept.len() >= 4 {
        let next = median(&first_prices(kept[1..].iter()));
        if kept[0].instant || kept[0].chaos >= next * FIXER_RATIO {
            break;
        }
        dropped.insert(kept.remove(0).id.into(), DropReason::Fixer);
    }
    if thin_market && !kept[0].instant && kept[0].chaos < kept[1].chaos * THIN_FIXER_RATIO {
        dropped.insert(kept.remove(0).id.into(), DropReason::Fixer);
    }

    // Whispers far under the instant buyouts, while they're under half the
    // listings: when most sellers ask that, it's the market.
    let buyout_sellers: HashSet<&str> = kept.iter().filter(|k| k.instant).map(|k| k.account).collect();
    if buyout_sellers.len() >= UNDER_BUYOUT_SELLERS
        && let Some(line) = kept.iter().find(|k| k.instant).map(|k| k.chaos * UNDER_BUYOUT_RATIO)
    {
        let under = |k: &Row| !k.instant && k.chaos < line;
        if kept.iter().filter(|k| under(k)).count() * 2 < kept.len() {
            drop_where(&mut kept, &mut dropped, DropReason::Underbuy, under);
        }
    }

    let (risk, mut signals) = fix_risk(&kept, &dropped, listings, &times);
    let mut say = |kind, text: String| signals.push(Signal { kind, text });

    let no_rate = if worth.divine().is_some() {
        0
    } else {
        listings.iter().filter(|l| !l.is_mine && l.price_currency == "divine" && l.price_amount > 0.0).count()
    };
    match unvalued {
        Some("divine") => say(SignalKind::NoRate, "No price estimate: there's no divine rate for this league".into()),
        Some(c) => say(SignalKind::NoRate, format!("No price estimate: there's no rate for {c} in this league")),
        None if no_rate > 0 => say(
            SignalKind::NoRate,
            format!("{no_rate} {} in divines left out: there's no divine rate for this league", if no_rate == 1 { "listing" } else { "listings" }),
        ),
        None => {}
    }

    if kept.is_empty() {
        return Insight {
            kept: vec![],
            dropped,
            prices,
            ceiling: None,
            range: None,
            floor: None,
            buyout: None,
            suggest: None,
            confidence: Confidence::None,
            risk,
            signals,
        };
    }

    // A real buyout far under the rest is a bargain, not a price to match. A
    // small minority only: two of four is a split market.
    let mut floor_at = 0;
    let mut bargain = false;
    while floor_at < MAX_BELOW_FLOOR.min(kept.len() / 3) {
        let rest = first_prices(kept[floor_at + 1..].iter());
        let next = if rest.len() >= 3 { median(&rest) } else { rest.first().copied().unwrap_or(f64::NAN) };
        let ratio = if kept.len() >= 4 { FIXER_RATIO } else { THIN_FIXER_RATIO };
        if kept[floor_at].chaos >= next * ratio {
            break;
        }
        bargain |= kept[floor_at].instant && kept[floor_at].age.is_some_and(|a| a <= OLD);
        floor_at += 1;
    }
    let floor = kept[floor_at].chaos;

    // A seller's stash pile is one opinion, however many rows it fills.
    let mut window = cap_per_seller(&kept, true);
    window.truncate(WINDOW);
    let range = Range { low: window[0].chaos, fair: weighted_median(&window), high: window[window.len() - 1].chaos };
    let spread = range.high / floor;
    let opinions = cap_per_seller(&kept, false).len();
    let mut confidence = match opinions {
        8.. if spread <= 2.0 => Confidence::High,
        4.. if spread <= 4.0 => Confidence::Medium,
        _ => Confidence::Low,
    };
    if no_rate > 0 {
        confidence = Confidence::Low;
    }

    if window.iter().all(|k| k.age.is_some_and(|a| a > OLD)) {
        if window.iter().all(|k| k.instant) {
            say(
                SignalKind::Old,
                "These can be bought instantly and none has sold in over a week, so it's unlikely to sell for more".into(),
            );
        } else {
            confidence = Confidence::Low;
            say(SignalKind::Old, "The cheapest listings are all over a week old, so this may not be what it really sells for".into());
        }
    }

    let cheapest_instant = kept.iter().find(|k| k.instant).map(|k| k.chaos);
    let buyout = kept.iter().find(|k| k.instant && k.chaos >= floor && k.chaos <= range.fair * BUYOUT_NEAR_FAIR).map(|k| k.chaos);
    if let Some(c) = cheapest_instant.filter(|c| bargain && floor - c >= SNIPE_MIN_SAVING) {
        let each = worth.rates.to_small(c);
        let shown = match each {
            _ if each < 0.1 => "under 0.1".into(),
            _ if each < 10.0 => js::num(js::round(each * 10.0) / 10.0),
            _ => js::num(js::round(each)),
        };
        let unit = worth.rates.small_suffix();
        say(SignalKind::Snipe, format!("An instant buyout at {shown}{unit} sits far under the rest, so it may be worth buying"));
    }

    Insight {
        kept: kept.iter().map(|k| Kept { id: k.id.into(), chaos: k.chaos, weight: k.weight, instant: k.instant }).collect(),
        dropped,
        prices,
        ceiling: cheapest_instant.map(|c| c.max(range.fair)),
        range: Some(range),
        floor: Some(floor),
        buyout,
        // Under 10c a whole chaos is too big a cut, so match the floor.
        suggest: Some(Suggest { fast: if floor >= 10.0 { floor * 0.97 } else { floor }, patient: range.fair.max(floor) }),
        confidence,
        risk,
        signals,
    }
}

fn drop_where(kept: &mut Vec<Row>, dropped: &mut Dropped, why: DropReason, gone: impl Fn(&Row) -> bool) {
    kept.retain(|k| {
        let go = gone(k);
        if go {
            dropped.insert(k.id.into(), why);
        }
        !go
    });
}

fn cap_per_seller<'a>(rows: &'a [Row<'a>], keep_buyouts: bool) -> Vec<&'a Row<'a>> {
    let mut seen: HashMap<&str, u32> = HashMap::new();
    rows.iter()
        .filter(|r| {
            if keep_buyouts && r.instant {
                return true;
            }
            let n = seen.entry(r.account).or_default();
            *n += 1;
            *n <= MAX_ROWS_PER_SELLER
        })
        .collect()
}

/// One seller's pile of copies far under what others ask drags the price down
/// and isn't there to sell. Every whisper listing of theirs under the line goes.
fn drop_walls(kept: &mut Vec<Row>, dropped: &mut Dropped) {
    let pile = |row: &Row| -> u32 {
        kept.iter().filter(|k| !k.instant && k.account == row.account && k.chaos == row.chaos).map(|k| k.copies).sum()
    };
    let mut walls: HashSet<String> = HashSet::new();
    for row in kept.iter().take(WINDOW) {
        if row.instant || pile(row) < WALL_COPIES {
            continue;
        }
        let others = first_prices(kept.iter().filter(|k| k.account != row.account));
        if others.len() >= 3 && row.chaos < median(&others) * WALL_RATIO {
            walls.insert(row.account.into());
        }
    }
    if walls.is_empty() {
        return;
    }
    let line = median(&first_prices(kept.iter().filter(|k| !walls.contains(k.account)))) * WALL_RATIO;
    // With no one else left the line is NaN, and the wall goes.
    drop_where(kept, dropped, DropReason::Wall, |k| !k.instant && walls.contains(k.account) && !(k.chaos >= line));
}

/// Several listings of the last hour, far under those already there.
fn drop_dumps(kept: &mut Vec<Row>, dropped: &mut Dropped) {
    let older = first_prices(kept.iter().filter(|k| k.age.is_none_or(|a| a > DUMP_AGE)));
    if older.len() < 3 {
        return;
    }
    let line = median(&older) * DUMP_RATIO;
    let dump = |k: &Row| !k.instant && k.age.is_some_and(|a| a <= DUMP_AGE) && k.chaos < line;
    if kept.iter().filter(|k| dump(k)).count() >= DUMP_MIN {
        drop_where(kept, dropped, DropReason::Dump, dump);
    }
}

fn fix_risk(kept: &[Row], dropped: &Dropped, listings: &[Listing], times: &impl Fn(&Listing) -> u32) -> (FixRisk, Vec<Signal>) {
    let of = |why: DropReason| listings.iter().filter(move |l| dropped.get(&l.id) == Some(&why));
    let count = |why| of(why).map(times).sum::<u32>();
    let (walls, dumps, under) = (count(DropReason::Wall), count(DropReason::Dump), count(DropReason::Underbuy));
    let bait = count(DropReason::Fixer) + under;
    let mut signals = vec![];
    let mut say = |kind, text: String| signals.push(Signal { kind, text });
    if walls > 0 {
        let sellers = of(DropReason::Wall).map(|l| &l.account_name).collect::<HashSet<_>>().len();
        say(
            SignalKind::Wall,
            if sellers == 1 {
                format!("One seller listed {walls} copies far under everyone else")
            } else {
                format!("{sellers} sellers listed {walls} copies far under everyone else")
            },
        );
    }
    if dumps > 0 {
        say(SignalKind::Dump, format!("{dumps} cheap listings all appeared in the last hour"));
    }
    if bait > 0 {
        say(
            SignalKind::Bait,
            match (under == bait, bait) {
                (true, 1) => "One whisper listing far under the instant buyouts: likely bait".into(),
                (true, n) => format!("{n} whisper listings far under the instant buyouts: likely bait"),
                (false, 1) => "One bait listing far under the rest".into(),
                (false, n) => format!("{n} bait listings far under the rest"),
            },
        );
    }
    let sellers = kept.iter().map(|k| k.account).collect::<HashSet<_>>().len();
    let thin = (1..4).contains(&kept.len()) && sellers <= 2 && kept.iter().any(|k| !k.instant);
    if thin {
        say(SignalKind::Thin, "Few listings from one or two sellers: easy to fake, check by hand".into());
    } else if kept.len() >= 4 && sellers == 1 {
        say(SignalKind::OneSeller, format!("All {} listings are from one seller: check by hand", kept.len()));
    }
    let level = match bait {
        _ if walls > 0 || dumps > 0 => 3,
        0 => 0,
        1 => 1,
        _ => 2,
    };
    let risk = [FixRisk::None, FixRisk::Low, FixRisk::Medium, FixRisk::High][(level + usize::from(thin)).min(3)];
    (risk, signals)
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct NotePrice {
    pub amount: f64,
    /// "chaos", "divine" or "exalted".
    pub currency: &'static str,
}

impl NotePrice {
    /// Rounded to a price a player would type.
    pub fn of(chaos: f64, rates: &Rates) -> NotePrice {
        if let Some(d) = rates.divine.filter(|d| *d != 0.0 && chaos >= *d) {
            let div = chaos / d;
            let amount = if div >= 20.0 { div.floor() } else { (div * 10.0).floor() / 10.0 };
            return NotePrice { amount: amount.max(1.0), currency: "divine" };
        }
        let n = rates.to_small(chaos);
        let amount = match n {
            _ if n >= 100.0 => (n / 5.0).floor() * 5.0,
            _ if n >= 2.0 => n.floor(),
            _ => 1.0,
        };
        NotePrice { amount, currency: if rates.small_exalt().is_some() { "exalted" } else { "chaos" } }
    }
    pub fn text(&self) -> String {
        format!("~b/o {} {}", js::num(self.amount), self.currency)
    }
}
