//! The filter names a transfigured gem by its plain gem and a condition (gem-bases.ts).

use crate::doc::{Block, Chunk, Doc};
use crate::items::Ns;
use crate::{Ctx, Str, cond, js};

pub fn plain<'a>(cx: &Ctx<'a>, name: &str) -> Option<&'a Str> {
    let g = cx.tables.items.get(Ns::Gem, name)?.gem.as_ref()?;
    g.normal.as_ref().filter(|n| g.transfigured && !n.is_empty())
}

pub fn rename(cx: &Ctx, doc: &mut Doc) -> usize {
    if cx.poe2() {
        return 0;
    }
    let mut changed = 0;
    let mut at = 0;
    while at < doc.chunks.len() {
        if let Some(copy) = doc.chunks[at].block_mut().and_then(|b| one(cx, b, &mut changed)) {
            doc.chunks.insert(at, Chunk::Block(Box::new(copy)));
            at += 1;
        }
        at += 1;
    }
    changed
}
/// The rule for the transfigured ones, when a rule has to be split.
fn one(cx: &Ctx, b: &mut Block, changed: &mut usize) -> Option<Block> {
    let hits = |c: &crate::doc::Cond| c.key == "BaseType" && c.values.iter().any(|v| plain(cx, v).is_some());
    let lists = b.conditions.iter().filter(|c| hits(c)).count();
    if lists == 0 {
        return None;
    }
    *changed += 1;
    b.dirty = true;
    let only = b.cond("TransfiguredGem").map(|c| c.first().eq_ignore_ascii_case("true"));
    let split = lists == 1 && b.conditions.iter().filter(|c| c.key == "BaseType").count() == 1;
    if only == Some(true) || !split {
        for c in b.conditions.iter_mut().filter(|c| hits(c)) {
            c.values = js::unique(c.values.iter().map(|v| plain(cx, v).unwrap_or(v).clone()));
        }
        return None;
    }
    let list = b.conditions.iter_mut().find(|c| c.key == "BaseType")?;
    let moved = js::unique(list.values.iter().filter_map(|v| plain(cx, v).cloned()));
    list.values.retain(|v| plain(cx, v).is_none());
    let empty = list.values.is_empty();
    if only == Some(false) {
        b.disabled |= empty;
        return None;
    }
    let mut conditions = b.conditions.clone();
    for c in &mut conditions {
        if c.key == "BaseType" {
            c.values = moved.clone();
        }
    }
    conditions.push(cond!("TransfiguredGem", "", "True"));
    if empty {
        b.conditions = conditions;
        return None;
    }
    Some(Block { conditions, raw: Vec::new(), dirty: true, added: true, muted: None, ..b.clone() })
}
