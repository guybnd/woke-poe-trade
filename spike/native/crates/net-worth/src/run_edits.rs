//! What you can change of a run's rows, and what does it back.
use crate::outside::{Edit, Held, of_held, of_item, of_tally};
use crate::runs::{Cost, Manual, Once, Run};

/// Which row.
#[derive(Clone, Debug, PartialEq)]
pub enum What { /** By the tally's key. */ Item(String), /** A listing or a sale. */ Sale(String), Held(String), /** Left by the run before. */ Carried(String), Cost(String), Once(String), Manual(String) }
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Change {
    Out(bool),
    /// As it was read.
    Reset,
    Remove,
    /// None: as it is. `bought`, of a cost: none of it when that was emptied.
    Set { count: Option<f64>, each: Option<f64>, bought: Option<Option<f64>> },
}
pub type With = Box<dyn Fn(&mut Run) + Send>;

/// Takes one out, and what puts it back where it was.
fn put<T: Clone + Send + 'static>(list: &[T], is: impl Fn(&T) -> bool, of: fn(&mut Run) -> &mut Vec<T>) -> Option<With> {
    let at = list.iter().position(is)?;
    let one = list[at].clone();
    Some(Box::new(move |r| { let l = of(r); l.insert(at.min(l.len()), one.clone()) }))
}
impl What {
    /// Of `Run::edits`; costs and what was put in by hand are changed themselves.
    fn key(&self) -> Option<String> { match self { What::Item(k) => Some(of_tally(k)), What::Sale(id) => Some(of_item(id)), What::Held(id) => Some(of_held(id)), _ => None } }
    pub fn change(&self, run: &mut Run, c: Change) {
        if let Some(key) = self.key().filter(|_| c != Change::Remove) {
            return run.change(key, |e| match c {
                Change::Out(on) => e.out = on,
                Change::Reset => *e = Edit { out: e.out, ..Edit::default() },
                Change::Set { count, each, .. } => (e.count, e.each) = (count.or(e.count), each.or(e.each)),
                Change::Remove => {}
            })
        }
        match (self, c) {
            (What::Held(id), Change::Remove) => run.held.retain(|h| h.id != *id),
            (What::Carried(id), Change::Remove) => run.carried.retain(|h| h.id != *id),
            (What::Cost(id), Change::Remove) => run.costs.retain(|x| x.id != *id),
            (What::Once(id), Change::Remove) => run.once.retain(|x| x.id != *id),
            (What::Manual(id), Change::Remove) => run.manual.retain(|x| x.id != *id),
            (What::Cost(id), Change::Set { count, each, bought }) => if let Some(x) = run.costs.iter_mut().find(|x| x.id == *id) {
                // A price you type stays: it follows poe.ninja's no longer.
                if each.is_some_and(|e| (e - x.unit_chaos).abs() > 1e-6) { x.live = false }
                (x.qty, x.unit_chaos, x.bought) = (count.unwrap_or(x.qty), each.unwrap_or(x.unit_chaos), bought.unwrap_or(x.bought));
            },
            (What::Manual(id), Change::Set { count, each, .. }) => if let Some(x) = run.manual.iter_mut().find(|x| x.id == *id) { (x.count, x.each) = (count.unwrap_or(x.count), each.unwrap_or(x.each)) },
            _ => {}
        }
    }
    /// For the note after it. None: there is nothing to do back.
    pub fn back(&self, run: &Run, c: Change) -> Option<With> {
        match c {
            Change::Out(on) => { let what = self.clone(); Some(Box::new(move |r| what.change(r, Change::Out(!on)))) }
            Change::Remove => match self {
                What::Held(id) => put::<Held>(&run.held, |x| x.id == *id, |r| &mut r.held),
                What::Carried(id) => put::<Held>(&run.carried, |x| x.id == *id, |r| &mut r.carried),
                What::Cost(id) => put::<Cost>(&run.costs, |x| x.id == *id, |r| &mut r.costs),
                What::Once(id) => put::<Once>(&run.once, |x| x.id == *id, |r| &mut r.once),
                What::Manual(id) => put::<Manual>(&run.manual, |x| x.id == *id, |r| &mut r.manual),
                _ => None,
            },
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_row_is_changed_and_put_back() {
        let cost = |id: &str| Cost { id: id.into(), name: id.into(), qty: 1., unit_chaos: 5., live: true, bought: Some(20.), ..Cost::default() };
        let run = Run { costs: vec![cost("a"), cost("b"), cost("c")], ..Run::new("r".into(), "L", "Maps", 0) };
        let mut r = run.clone();
        let b = What::Cost("b".into());
        let back = b.back(&r, Change::Remove).unwrap();
        b.change(&mut r, Change::Remove);
        assert_eq!(r.costs.len(), 2);
        back(&mut r);
        assert_eq!(r, run);
        b.change(&mut r, Change::Set { count: Some(4.), each: None, bought: Some(None) });
        assert_eq!(r.costs[1], Cost { qty: 4., bought: None, ..cost("b") }, "its price still follows");
        b.change(&mut r, Change::Set { count: None, each: Some(6.), bought: None });
        assert_eq!((r.costs[1].live, r.costs[1].unit_chaos), (false, 6.));

        let (doc, mut r) = (What::Item("The Doctor".into()), run.clone());
        doc.change(&mut r, Change::Set { count: None, each: Some(900.), bought: None });
        let back = doc.back(&r, Change::Out(true)).unwrap();
        doc.change(&mut r, Change::Out(true));
        assert_eq!(r.edits["tally:The Doctor"], Edit { out: true, count: None, each: Some(900.) });
        back(&mut r);
        doc.change(&mut r, Change::Reset);
        assert_eq!(r, run, "with nothing left of it, it goes");
    }
}
