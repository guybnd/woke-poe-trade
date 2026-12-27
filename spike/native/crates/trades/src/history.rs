//! Offers that closed without a trade, kept until you remove them: a wrong click
//! is never final. After `useOfferHistory` in trade/log-store.ts. The list changes
//! at once; what is to be written comes back as a `Save`, and one that fails is
//! told with `failed`.
use crate::book::Offer;
use std::collections::HashSet;

#[derive(Clone, Debug, PartialEq)]
pub enum What { Keep(Box<Offer>), Delete(String) }
#[derive(Clone, Debug, PartialEq)]
enum Back { Nothing, /** The row as saved, unless it changed since. */ Drop(u64), /** What stood there before. */ Put(String, Option<Box<Offer>>) }
#[derive(Clone, Debug, PartialEq)]
pub struct Save { pub what: What, back: Back }

#[derive(Default)]
pub struct History { rows: Vec<(u64, Offer)>, count: u64, /** Removed here, while a read may still bring them. */ deleted: HashSet<String> }

impl History {
    /// Newest first, with those that are only there for a restart.
    pub fn all(&self) -> impl Iterator<Item = &Offer> { self.rows.iter().map(|r| &r.1) }
    pub fn get(&self, id: &str) -> Option<&Offer> { self.all().find(|o| o.id == id) }
    fn drop(&mut self, id: &str) { self.rows.retain(|r| r.1.id != id) }
    fn put(&mut self, o: Offer) -> u64 {
        self.drop(&o.id);
        self.count += 1;
        self.rows.insert(0, (self.count, o));
        self.rows.sort_by_key(|r| std::cmp::Reverse(r.1.closed_at.unwrap_or(0)));
        self.count
    }

    /// The file was read. What was added meanwhile wins. What has done its job goes from
    /// the file: removed offers a restart can't bring back, and those marked as traded.
    pub fn loaded(&mut self, list: Vec<Offer>, now: i64) -> Vec<Save> {
        for o in list.into_iter().rev() { if self.get(&o.id).is_none() && !self.deleted.contains(&o.id) { self.put(o); } }
        let gone: Vec<String> = self.all().filter(|o| (o.removed_at.is_some() || o.traded) && !o.may_return(now)).map(|o| o.id.clone()).collect();
        gone.iter().map(|id| self.remove(id)).collect()
    }
    pub fn add(&mut self, o: &Offer) -> Save {
        let o = Offer { reopened_at: None, removed_at: None, ..o.clone() };
        self.deleted.remove(&o.id);
        // Not in the list either if it can't be saved, so that the next offer to close tries it again.
        Save { back: Back::Drop(self.put(o.clone())), what: What::Keep(Box::new(o)) }
    }
    /// It stays until the offer closes again, so that a restart can't lose it.
    pub fn reopened(&mut self, id: &str, at: i64) -> Option<Save> {
        let o = Offer { reopened_at: Some(at), removed_at: None, ..self.get(id)?.clone() };
        self.put(o.clone());
        Some(Save { what: What::Keep(Box::new(o)), back: Back::Nothing })
    }
    /// After a restart too long ago: an old one like the others.
    pub fn forget_reopened(&mut self, id: &str) { if let Some(r) = self.rows.iter_mut().find(|r| r.1.id == id) { r.1.reopened_at = None } }
    pub fn remove(&mut self, id: &str) -> Save {
        self.deleted.insert(id.into());
        self.drop(id);
        Save { what: What::Delete(id.into()), back: Back::Nothing }
    }
    /// You removed the row. While a restart could still read its whisper, it stays unseen.
    pub fn discard(&mut self, o: &Offer, now: i64) -> Save {
        let back = Back::Put(o.id.clone(), self.get(&o.id).cloned().map(Box::new));
        if !o.may_return(now) { return Save { back, ..self.remove(&o.id) } }
        let o = Offer { reopened_at: None, removed_at: Some(now), ..o.clone() };
        self.put(o.clone());
        Save { what: What::Keep(Box::new(o)), back }
    }
    /// It couldn't be written. Only its own row goes back.
    pub fn failed(&mut self, save: Save) {
        match save.back {
            Back::Nothing => {}
            Back::Drop(nth) => self.rows.retain(|r| r.0 != nth),
            Back::Put(id, before) => {
                self.deleted.remove(&id);
                self.drop(&id);
                if let Some(o) = before { self.put(*o); }
            }
        }
    }
    /// Closed by you before this whisper came up again as the log was read back.
    pub fn closed_before(&self, o: &Offer) -> bool {
        self.all().any(|h| h.dir == o.dir && h.who == o.who && h.item == o.item && h.closed_at.unwrap_or(0) >= o.at)
    }
}
