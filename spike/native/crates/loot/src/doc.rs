//! A filter file as rules (parse.ts): read, change, write back. Untouched
//! rules are written exactly as read; changed ones are formatted afresh.

use crate::{Str, js, l};
use std::fmt::Write;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Visibility {
    Show,
    Hide,
    Minimal,
}
impl Visibility {
    pub fn as_str(self) -> &'static str {
        match self {
            Visibility::Show => "Show",
            Visibility::Hide => "Hide",
            Visibility::Minimal => "Minimal",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct Cond {
    pub key: Str,
    #[serde(default)]
    pub op: Str,
    #[serde(default)]
    pub count: Option<i64>,
    pub values: Vec<Str>,
    /// Written without quotes in the file it came from; None for rules we make.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bare: Option<bool>,
    #[serde(default, rename = "assumeMet", skip_serializing_if = "std::ops::Not::not")]
    pub assume_met: bool,
}
impl Cond {
    pub fn new<V: ToStr>(key: Str, op: Str, values: impl IntoIterator<Item = V>) -> Cond {
        Cond { key, op, count: None, values: values.into_iter().map(|v| v.to_str()).collect(), bare: None, assume_met: false }
    }
    pub fn is_bases(&self) -> bool {
        self.key == "BaseType" && (self.op == "==" || self.op == "=")
    }
    pub fn first(&self) -> &str {
        self.values.first().map_or("", |v| v)
    }
    pub fn has(&self, v: &str) -> bool {
        self.values.iter().any(|x| x == v)
    }
}

/// What a condition's value or an action's argument can be made from.
pub trait ToStr {
    fn to_str(self) -> Str;
}
impl ToStr for Str {
    fn to_str(self) -> Str {
        self
    }
}
impl ToStr for &Str {
    fn to_str(self) -> Str {
        self.clone()
    }
}
impl ToStr for &str {
    fn to_str(self) -> Str {
        Str::from(self)
    }
}
impl ToStr for f64 {
    fn to_str(self) -> Str {
        js::num(self)
    }
}
impl ToStr for i64 {
    fn to_str(self) -> Str {
        Str::from(self.to_string())
    }
}

/// `cond!("Rarity", "<=", "Rare")`, `cond!("BaseType", "==", ..names)`.
#[macro_export]
macro_rules! cond {
    ($key:literal, $op:literal, ..$values:expr) => {
        $crate::doc::Cond::new($crate::l!($key), $crate::l!($op), $values)
    };
    ($key:literal, $op:literal, $($v:literal),+) => {
        $crate::doc::Cond { key: $crate::l!($key), op: $crate::l!($op), count: None, values: vec![$($crate::l!($v)),+], bare: None, assume_met: false }
    };
    ($key:literal, $op:literal, $v:expr) => {
        $crate::doc::Cond::new($crate::l!($key), $crate::l!($op), [$v])
    };
}

#[derive(Debug, Clone, PartialEq)]
pub struct Action {
    pub key: Str,
    pub args: Vec<Str>,
}
impl Action {
    pub fn new<V: ToStr>(key: Str, args: impl IntoIterator<Item = V>) -> Action {
        Action { key, args: args.into_iter().map(|v| v.to_str()).collect() }
    }
}

/// `act!("SetFontSize", 45)`: numbers and texts.
#[macro_export]
macro_rules! act {
    ($key:literal $(, $v:expr)*) => {
        $crate::doc::Action { key: $crate::l!($key), args: vec![$($crate::doc::ToStr::to_str($v)),*] }
    };
}

/// What hiding took off a rule, to give back when it shows again.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Muted {
    pub removed: Vec<Action>,
    pub added_disable: bool,
}

/// One rule. An empty `kind` or `tier` is JavaScript's null.
#[derive(Debug, Clone, PartialEq)]
pub struct Block {
    pub line: u32,
    pub visibility: Visibility,
    pub disabled: bool,
    pub comment: Str,
    pub kind: Str,
    pub tier: Str,
    pub conditions: Vec<Cond>,
    pub actions: Vec<Action>,
    pub goes_on: bool,
    pub section: Str,
    pub subsection: Str,
    pub raw: Vec<Str>,
    pub dirty: bool,
    pub added: bool,
    pub inherited: bool,
    pub edit_id: Option<f64>,
    pub unlooked: Option<Vec<Action>>,
    pub look_only: bool,
    pub muted: Option<Box<Muted>>,
    /// The Loot section a rule was made for, and whether its text colour is your own.
    pub cat: Option<crate::cats::Cat>,
    pub own_text: bool,
    /// Rules with the same number (not 0) hold one BaseType list, as in today's
    /// app: moving an item in or out of one does it to all of them.
    pub twin: u32,
}

impl Block {
    /// A rule the app makes: written from its parts, a blank line after it.
    pub fn made(visibility: Visibility, comment: Str, kind: Str, tier: Str, conditions: Vec<Cond>, actions: Vec<Action>) -> Block {
        Block {
            line: 1,
            visibility,
            disabled: false,
            comment,
            kind,
            tier,
            conditions,
            actions,
            goes_on: false,
            section: Str::new(),
            subsection: Str::new(),
            raw: Vec::new(),
            dirty: true,
            added: true,
            inherited: false,
            edit_id: None,
            unlooked: None,
            look_only: false,
            muted: None,
            cat: None,
            own_text: false,
            twin: 0,
        }
    }
    pub fn cond(&self, key: &str) -> Option<&Cond> {
        self.conditions.iter().find(|c| c.key == key)
    }
    pub fn bases(&self) -> Option<&Cond> {
        self.conditions.iter().find(|c| c.is_bases())
    }
    pub fn hidden(&self) -> bool {
        self.visibility == Visibility::Hide
    }
    pub fn shows(&self) -> bool {
        self.visibility == Visibility::Show
    }
    pub fn is_ours(&self) -> bool {
        self.kind.starts_with("woke->")
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Chunk {
    Raw(Vec<Str>),
    Block(Box<Block>),
}
impl Chunk {
    pub fn block(&self) -> Option<&Block> {
        match self {
            Chunk::Block(b) => Some(b),
            Chunk::Raw(_) => None,
        }
    }
    pub fn block_mut(&mut self) -> Option<&mut Block> {
        match self {
            Chunk::Block(b) => Some(b),
            Chunk::Raw(_) => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Doc {
    pub chunks: Vec<Chunk>,
    pub version: Option<Str>,
    pub strictness: Option<Str>,
    pub crlf: bool,
    pub bom: bool,
    pub ruthless: bool,
}

impl Doc {
    pub fn blocks(&self) -> impl DoubleEndedIterator<Item = &Block> {
        self.chunks.iter().filter_map(Chunk::block)
    }
    pub fn blocks_mut(&mut self) -> impl DoubleEndedIterator<Item = &mut Block> {
        self.chunks.iter_mut().filter_map(Chunk::block_mut)
    }
    /// The chunk the first rule that fits sits at.
    pub fn at(&self, fits: impl Fn(&Block) -> bool) -> Option<usize> {
        self.chunks.iter().position(|c| c.block().is_some_and(&fits))
    }
    pub fn first(&self) -> Option<usize> {
        self.at(|_| true)
    }
    /// Puts rules in front of a chunk; they take the next rule's line.
    pub fn insert(&mut self, at: usize, mut blocks: Vec<Block>) {
        if blocks.is_empty() {
            return;
        }
        let line = self.chunks[at..].iter().find_map(Chunk::block).or_else(|| self.blocks().next_back()).map_or(1, |b| b.line);
        for b in &mut blocks {
            b.line = line;
        }
        self.splice(at, blocks);
    }
    pub fn splice(&mut self, at: usize, blocks: Vec<Block>) {
        self.chunks.splice(at..at, blocks.into_iter().map(|b| Chunk::Block(Box::new(b))));
    }
    /// In front of every rule (insertBuildBlocks).
    pub fn insert_top(&mut self, mut blocks: Vec<Block>) {
        if blocks.is_empty() {
            return;
        }
        let line = self.blocks().next().map_or(1, |b| b.line);
        for b in &mut blocks {
            b.line = line;
        }
        let at = self.first().unwrap_or(self.chunks.len());
        self.splice(at, blocks);
    }
}

// ---- reading -----------------------------------------------------------------

pub fn is_action(key: &str) -> bool {
    ACTION_KEYS.contains(&key)
}
const ACTION_KEYS: [&str; 14] = [
    "SetFontSize", "SetTextColor", "SetBorderColor", "SetBackgroundColor", "PlayAlertSound", "PlayAlertSoundPositional",
    "CustomAlertSound", "CustomAlertSoundOptional", "DisableDropSound", "EnableDropSound", "DisableDropSoundIfAlertSound",
    "EnableDropSoundIfAlertSound", "PlayEffect", "MinimapIcon",
];

struct Header<'a> {
    off: bool,
    visibility: Visibility,
    comment: Option<&'a str>,
}

/// `Show # comment`, `#Hide`: a rule's first line.
fn header(line: &str) -> Option<Header<'_>> {
    let (off, rest) = match line.strip_prefix('#') {
        Some(r) => (true, r),
        None => (false, line),
    };
    let rest = rest.trim_start();
    let (visibility, rest) = [Visibility::Show, Visibility::Hide, Visibility::Minimal].into_iter().find_map(|v| rest.strip_prefix(v.as_str()).map(|r| (v, r)))?;
    if rest.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_') {
        return None;
    }
    let rest = rest.trim_start();
    if rest.is_empty() {
        return Some(Header { off, visibility, comment: None });
    }
    rest.strip_prefix('#').map(|c| Header { off, visibility, comment: Some(c) })
}

/// `# [[0100]] Name` (wide) or `# [0101] Name`.
fn section(line: &str, wide: bool) -> Option<&str> {
    let (open, close) = if wide { ("[[", "]]") } else { ("[", "]") };
    let rest = line.strip_prefix('#')?.trim_start().strip_prefix(open)?;
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    if digits == 0 {
        return None;
    }
    Some(rest[digits..].strip_prefix(close)?.trim_start())
}

/// `Word` at the start of a line: a capital, then letters, then not a word character.
fn capital_word(s: &str, min: usize) -> bool {
    let b = s.as_bytes();
    if !b.first().is_some_and(u8::is_ascii_uppercase) {
        return false;
    }
    let n = b[1..].iter().take_while(|c| c.is_ascii_alphabetic()).count();
    n >= min && !b.get(n + 1).is_some_and(|c| c.is_ascii_alphanumeric() || *c == b'_')
}

fn is_block_line(line: &str, disabled: bool) -> bool {
    let trimmed = line.trim_start();
    if trimmed.strip_prefix("Import").is_some_and(|r| !r.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_')) {
        return false;
    }
    let head = header(line).is_some();
    if head && !trimmed.starts_with('#') {
        return false;
    }
    if line.len() != trimmed.len() && !trimmed.is_empty() {
        return true;
    }
    if !disabled {
        return capital_word(line, 1) && !head;
    }
    let Some(rest) = line.strip_prefix('#') else { return false };
    let body = rest.trim_start();
    let gap = rest.len() - body.len();
    (rest.starts_with('\t') || gap >= 2) && capital_word(body, 1)
}

fn strip_comment(line: &str) -> &str {
    let mut quoted = false;
    for (i, c) in line.bytes().enumerate() {
        match c {
            b'"' => quoted = !quoted,
            b'#' if !quoted => return &line[..i],
            _ => {}
        }
    }
    line
}

/// Splits a rule line's values: `"a b" c "d"`.
pub fn tokenize(text: &str) -> Vec<Str> {
    let mut out = Vec::new();
    let mut rest = text;
    loop {
        rest = rest.trim_start();
        if rest.is_empty() {
            return out;
        }
        if let Some(q) = rest.strip_prefix('"')
            && let Some(end) = q.find('"')
        {
            out.push(Str::from(&q[..end]));
            rest = &q[end + 1..];
            continue;
        }
        let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
        out.push(Str::from(&rest[..end]));
        rest = &rest[end..];
    }
}

pub fn parse_condition(key: &str, rest: &str) -> Cond {
    let op = ["==", "!=", "<=", ">=", "!", "<", ">", "="].into_iter().find(|op| rest.starts_with(op)).unwrap_or("");
    let mut text = rest[op.len()..].trim_start();
    let mut count = None;
    let digits = text.bytes().take_while(u8::is_ascii_digit).count();
    if digits > 0 {
        let after = text[digits..].trim_start();
        if after.len() < text.len() - digits && after.starts_with('"') {
            count = text[..digits].parse().ok();
            text = after;
        }
    }
    let text = text.trim();
    Cond {
        key: shared(key),
        op: shared(op),
        count,
        values: tokenize(text),
        bare: (!text.is_empty()).then(|| !text.contains('"')),
        assume_met: false,
    }
}

/// The words every rule repeats are kept once.
fn shared(s: &str) -> Str {
    macro_rules! words { ($($w:literal)*) => { match s { $($w => l!($w),)* _ => Str::from(s) } } }
    words!("" "==" ">=" "<=" "<" ">" "=" "Class" "BaseType" "Rarity" "AreaLevel" "ItemLevel" "Quality" "StackSize" "Sockets" "Corrupted"
        "Identified" "MapTier" "WaystoneTier" "SetFontSize" "SetTextColor" "SetBorderColor" "SetBackgroundColor" "PlayAlertSound" "PlayEffect" "MinimapIcon")
}

fn tag(comment: &str, mark: &str) -> Str {
    comment.match_indices(mark).find_map(|(i, _)| {
        let rest = &comment[i + mark.len()..];
        let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
        (end > 0).then(|| Str::from(&rest[..end]))
    }).unwrap_or_default()
}

/// A stable name for a rule without a tag, from its conditions.
pub fn untagged_tier(conditions: &[Cond]) -> Str {
    let list: Vec<_> = conditions.iter().map(|c| (&c.key, &c.op, c.count, &c.values)).collect();
    Str::from(format!("#{}", js::base36(js::hash(&serde_json::to_string(&list).unwrap()))))
}

pub fn parse(source: &str) -> Doc {
    let bom = source.starts_with('\u{feff}');
    let text = source.strip_prefix('\u{feff}').unwrap_or(source);
    let crlf = text.contains("\r\n");
    let lines: Vec<&str> = text.split('\n').map(|x| x.strip_suffix('\r').unwrap_or(x)).collect();
    let mut chunks: Vec<Chunk> = Vec::new();
    let mut raw: Vec<Str> = Vec::new();
    let mut sect = Str::new();
    let mut sub = Str::new();
    let mut gap = (usize::MAX, 0, false);
    let mut minimal = false;
    let blank_or_comment = |s: &str| s.trim().is_empty() || s.trim_start().starts_with('#');
    // Comments and blank lines inside a rule belong to it when a rule line follows.
    let mut rule_after_gap = |at: usize| {
        if gap.0 == usize::MAX || at < gap.0 || at >= gap.1 {
            let mut i = at;
            let mut rule = None;
            while i < lines.len() && blank_or_comment(lines[i]) {
                if header(lines[i]).is_some() || section(lines[i], true).is_some() || section(lines[i], false).is_some() {
                    rule = Some(false);
                    break;
                }
                i += 1;
            }
            gap = (at, i, rule.unwrap_or(i > at && i < lines.len() && is_block_line(lines[i], false)));
        }
        gap.2
    };
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        match section(line, true) {
            Some(name) if !name.trim().is_empty() => {
                sect = Str::from(name.trim());
                sub = Str::new();
            }
            _ => {
                if let Some(name) = section(line, false).map(str::trim).filter(|n| !n.is_empty()) {
                    sub = Str::from(name);
                }
            }
        }
        let head = header(line).filter(|h| !h.off || lines.get(i + 1).is_some_and(|n| is_block_line(n, true)));
        let Some(head) = head else {
            raw.push(Str::from(line));
            i += 1;
            continue;
        };
        if !raw.is_empty() {
            chunks.push(Chunk::Raw(std::mem::take(&mut raw)));
        }
        let comment = head.comment.unwrap_or("").trim();
        let mut b = Block::made(head.visibility, Str::from(comment), tag(comment, "$type->"), tag(comment, "$tier->"), Vec::new(), Vec::new());
        b.line = i as u32 + 1;
        b.disabled = head.off;
        b.section = sect.clone();
        b.subsection = sub.clone();
        b.raw = vec![Str::from(line)];
        b.dirty = false;
        b.added = false;
        minimal |= !b.disabled && b.visibility == Visibility::Minimal;
        i += 1;
        while i < lines.len() && (is_block_line(lines[i], b.disabled) || (!b.disabled && rule_after_gap(i))) {
            let line = lines[i];
            b.raw.push(Str::from(line));
            i += 1;
            let body = strip_comment(if b.disabled { line.strip_prefix('#').unwrap_or(line) } else { line }).trim();
            let n = body.bytes().take_while(u8::is_ascii_alphabetic).count();
            if n == 0 {
                continue;
            }
            let (key, rest) = (&body[..n], body[n..].trim_start());
            if key == "Continue" {
                b.goes_on = true;
            } else if ACTION_KEYS.contains(&key) {
                b.actions.push(Action { key: shared(key), args: tokenize(rest) });
            } else {
                b.conditions.push(parse_condition(key, rest));
            }
        }
        if b.kind.is_empty() {
            b.kind = Str::from(format!("untagged:{sect}"));
        }
        if b.tier.is_empty() {
            b.tier = untagged_tier(&b.conditions);
        }
        chunks.push(Chunk::Block(Box::new(b)));
    }
    if !raw.is_empty() {
        chunks.push(Chunk::Raw(raw));
    }
    let head = &lines[..lines.len().min(20)];
    Doc {
        chunks,
        version: head_word(head, "VERSION:"),
        strictness: head_word(head, "TYPE:"),
        crlf,
        bom,
        ruthless: minimal || head.iter().any(|l| {
            let Some(rest) = l.strip_prefix('#') else { return false };
            let rest = rest.trim_start().to_ascii_lowercase();
            rest.strip_prefix("filtertype:").is_some_and(|r| r.trim_start().starts_with("ruthless"))
                || ["type:", "style:"].iter().any(|k| rest.strip_prefix(k).is_some_and(|r| r.contains("ruthless")))
        }),
    }
}

fn head_word(head: &[&str], key: &str) -> Option<Str> {
    head.iter().find_map(|l| {
        let word = l.strip_prefix('#')?.trim_start().strip_prefix(key)?.split_whitespace().next()?;
        Some(Str::from(word))
    })
}

/// The `#TYPE:` word of a filter's text.
pub fn strictness_of(text: &str) -> Option<Str> {
    let lines: Vec<&str> = text.lines().take(60).collect();
    head_word(&lines, "TYPE:")
}

// ---- writing -----------------------------------------------------------------

const BARE_KEYS: [&str; 26] = [
    "ItemLevel", "DropLevel", "Quality", "AreaLevel", "MapTier", "GemLevel", "StackSize", "Height", "Width", "LinkedSockets",
    "Sockets", "SocketGroup", "CorruptedMods", "EnchantmentPassiveNum", "MemoryStrands", "Rarity", "HasInfluence", "BaseArmour",
    "BaseEnergyShield", "BaseEvasion", "BaseWard", "BaseDefencePercentile", "HasSearingExarchImplicit", "HasEaterOfWorldsImplicit",
    "ZanaMemory", "UnidentifiedItemTier",
];

fn plain_value(v: &str) -> bool {
    let digits = v.strip_prefix('-').unwrap_or(v);
    v == "True" || v == "False" || (!digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()))
}

pub fn write_condition(out: &mut String, c: &Cond) {
    let from = out.len();
    let bare = !c.values.iter().any(|v| v.contains(|c: char| c.is_whitespace() || c == '#'))
        && c.bare.unwrap_or_else(|| BARE_KEYS.contains(&c.key.as_str()) || c.key == "WaystoneTier" || c.values.iter().all(|v| plain_value(v)));
    out.push_str(&c.key);
    out.push(' ');
    if !c.op.is_empty() {
        out.push_str(&c.op);
        if let Some(n) = c.count {
            let _ = write!(out, "{n}");
        }
        out.push(' ');
    } else if let Some(n) = c.count {
        let _ = write!(out, "{n} ");
    }
    for (i, v) in c.values.iter().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        if bare {
            out.push_str(v);
        } else {
            let _ = write!(out, "\"{v}\"");
        }
    }
    out.truncate(from + out[from..].trim_end().len());
}

pub fn write_action(out: &mut String, a: &Action) {
    out.push_str(&a.key);
    let custom = a.key == "CustomAlertSound" || a.key == "CustomAlertSoundOptional";
    for (i, v) in a.args.iter().enumerate() {
        if custom && i == 0 {
            let _ = write!(out, " \"{v}\"");
        } else {
            out.push(' ');
            out.push_str(v);
        }
    }
}

/// A rule's lines, each ended by `eol`.
fn write_block(out: &mut String, b: &Block, eol: &str) {
    if !b.dirty {
        for line in &b.raw {
            out.push_str(line);
            out.push_str(eol);
        }
        return;
    }
    let prefix = if b.disabled { "#" } else { "" };
    out.push_str(prefix);
    out.push_str(b.visibility.as_str());
    if !b.comment.is_empty() {
        out.push_str(" # ");
        out.push_str(&b.comment);
    }
    out.push_str(eol);
    for c in &b.conditions {
        out.push_str(prefix);
        out.push('\t');
        write_condition(out, c);
        out.push_str(eol);
    }
    for a in &b.actions {
        out.push_str(prefix);
        out.push('\t');
        write_action(out, a);
        out.push_str(eol);
    }
    if b.goes_on {
        out.push_str(prefix);
        out.push_str("\tContinue");
        out.push_str(eol);
    }
    if !b.raw.first().is_some_and(|l| l.trim_start().starts_with('#')) {
        for line in b.raw.iter().skip(1).filter(|l| l.trim_start().starts_with('#')) {
            out.push_str(line);
            out.push_str(eol);
        }
    }
}

pub fn serialize(doc: &Doc, header: &[Str]) -> String {
    let eol = if doc.crlf { "\r\n" } else { "\n" };
    let mut out = String::with_capacity(256 * 1024);
    if header.is_empty() && doc.bom {
        out.push('\u{feff}');
    }
    for line in header {
        out.push_str(line);
        out.push_str(eol);
    }
    for chunk in &doc.chunks {
        match chunk {
            Chunk::Raw(lines) => {
                for line in lines {
                    out.push_str(line);
                    out.push_str(eol);
                }
            }
            Chunk::Block(b) => {
                write_block(&mut out, b, eol);
                if b.added {
                    out.push_str(eol);
                }
            }
        }
    }
    // Lines are joined, not ended.
    if out.ends_with(eol) {
        out.truncate(out.len() - eol.len());
    }
    out
}
