//! Where a setting is kept, and how it's read and written there.
use serde_json::{Map, Value};
use std::borrow::Cow;
use std::rc::Rc;
use std::sync::Arc;

/// What is kept apart from each other.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Doc {
    /** The tool's own entry in the settings, by the number the page was opened for. */ Tool,
    /** All of the settings. */ All,
    /** Settings › Look: texts by name ("woke.uiSize"), as today's page keeps them. */ Looks,
    /** The app's own switches, the same for both games (`woke-app.json`). */ App,
    /** What only is so, never kept: who is signed in, the leagues, what was asked. */ Facts,
}

/// Everything a page reads, as it is now.
#[derive(Clone, Default)]
pub struct Docs { pub settings: Arc<Value>, pub looks: Arc<Value>, pub app: Arc<Value>, pub facts: Arc<Value> }

/// Whose page it is, and what is true now.
#[derive(Clone, Copy)]
pub struct See<'a> { pub docs: &'a Docs, pub tool: Option<i64>, pub poe2: bool }
impl<'a> See<'a> {
    pub fn all(&self) -> &'a Value { &self.docs.settings }
    pub fn facts(&self) -> &'a Value { &self.docs.facts }
    /// Null when the player hasn't placed it.
    pub fn tool(&self) -> &'a Value { self.tool.and_then(|id| entry(self.all(), id)).unwrap_or(&Value::Null) }
    /// The first of another kind.
    pub fn other(&self, kind: &str) -> &'a Value { self.all()["widgets"].as_array().into_iter().flatten().find(|w| w["wmType"] == kind).unwrap_or(&Value::Null) }
    fn root(&self, doc: Doc) -> &'a Value {
        match doc { Doc::Tool => self.tool(), Doc::All => self.all(), Doc::Looks => &self.docs.looks, Doc::App => &self.docs.app, Doc::Facts => self.facts() }
    }
    pub fn get(&self, p: &Place) -> Value { p.read(self.root(p.doc), &self.around()) }
    pub fn on(&self, p: &Place) -> bool { self.get(p) == true }
    pub fn around(&self) -> Around<'a> { Around { poe2: self.poe2, facts: self.facts() } }
}
pub fn entry(settings: &Value, id: i64) -> Option<&Value> { settings["widgets"].as_array()?.iter().find(|w| w["wmId"] == id) }
fn entry_mut(settings: &mut Value, id: i64) -> Option<&mut Value> { settings["widgets"].as_array_mut()?.iter_mut().find(|w| w["wmId"] == id) }

/// Beside the value itself: what an odd place may need to know.
#[derive(Clone, Copy)]
pub struct Around<'a> { pub poe2: bool, pub facts: &'a Value }

type Get = Rc<dyn Fn(&Value, &Around) -> Value>;
type Put = Rc<dyn Fn(&mut Value, Value, &Around)>;
#[derive(Clone)]
enum How { Path(Vec<Cow<'static, str>>), By(Get, Put) }

/// One setting's place. `tool("ping")`, `all("woke.dock.peeks")`, `look("woke.uiSize")`, `app("autoUpdate")`.
#[derive(Clone)]
pub struct Place { pub doc: Doc, how: How, or: Value, /** None is written down as none: it's not the same there as never set. */ as_is: bool }

fn path(p: &'static str) -> Vec<Cow<'static, str>> { p.split('.').map(Cow::Borrowed).collect() }
/// Of the tool's own entry: "replies.busy" is `busy` in `replies`.
pub fn tool(p: &'static str) -> Place { Place { doc: Doc::Tool, how: How::Path(path(p)), or: Value::Null, as_is: false } }
pub fn all(p: &'static str) -> Place { Place { doc: Doc::All, ..tool(p) } }
/// The names of Look have dots of their own.
pub fn look(name: &'static str) -> Place { Place { doc: Doc::Looks, how: How::Path(vec![name.into()]), or: Value::Null, as_is: false } }
pub fn app(p: &'static str) -> Place { Place { doc: Doc::App, ..tool(p) } }
pub fn fact(p: &'static str) -> Place { Place { doc: Doc::Facts, ..tool(p) } }
/// A tool's field by a name only known as the app runs. No dots in it.
pub fn tool_field(name: String) -> Place { Place { doc: Doc::Tool, how: How::Path(vec![name.into()]), or: Value::Null, as_is: false } }
/// A place in the entry of that tool, whatever page it's on.
pub fn at_tool(id: i64, at: Place) -> Place {
    let (a, b, or) = (at.clone(), at.clone(), at.or.clone());
    Place { or, as_is: true, ..by(Doc::All, move |v, x| entry(v, id).map_or(Value::Null, |e| a.read(e, x)), move |v, n, x| if let Some(e) = entry_mut(v, id) { if n.is_null() { b.write_as_is(e, n, x) } else { b.write(e, n, x) } }) }
}
/// One that isn't simply a field. `put` changes `doc` in place, and nothing it needn't:
/// it's called on the settings as they are then, not as they were when the page was drawn.
pub fn by(doc: Doc, get: impl Fn(&Value, &Around) -> Value + 'static, put: impl Fn(&mut Value, Value, &Around) + 'static) -> Place {
    Place { doc, how: How::By(Rc::new(get), Rc::new(put)), or: Value::Null, as_is: false }
}

impl Place {
    /// What it reads as while it was never set.
    pub fn or(mut self, v: impl Into<Value>) -> Place { self.or = v.into(); self }
    /// A name under it that is only known as the app runs: a mechanic, a rune.
    pub fn at(&self, key: impl Into<String>) -> Place {
        let key = key.into();
        match &self.how {
            How::Path(p) => { let mut p = p.clone(); p.push(key.into()); Place { doc: self.doc, how: How::Path(p), or: Value::Null, as_is: false } }
            How::By(..) => {
                let (up, k) = (self.clone(), key.clone());
                let (up2, k2) = (self.clone(), key);
                by(self.doc, move |v, a| up.read(v, a)[&k].clone(), move |root, v, a| {
                    let mut o = up2.read(root, a);
                    put_at(&mut o, &[k2.clone().into()], v);
                    up2.write(root, o, a);
                })
            }
        }
    }
    /// The same place, shown and typed another way.
    pub fn as_(&self, show: impl Fn(Value) -> Value + 'static, keep: impl Fn(Value) -> Value + 'static) -> Place {
        let (a, b) = (self.clone(), self.clone());
        by(self.doc, move |v, x| show(a.read(v, x)), move |root, v, x| b.write(root, keep(v), x))
    }
    pub fn read(&self, root: &Value, around: &Around) -> Value {
        let v = match &self.how {
            How::Path(p) => p.iter().fold(root, |v, k| &v[k.as_ref()]).clone(),
            How::By(get, _) => get(root, around),
        };
        if v.is_null() { self.or.clone() } else { v }
    }
    /// Null takes it out: never set again. Of a key it says that it was taken off: see `nulls`.
    pub fn write(&self, root: &mut Value, v: Value, around: &Around) {
        if self.as_is { return self.write_as_is(root, v, around) }
        match &self.how { How::Path(p) => put_at(root, p, v), How::By(_, put) => put(root, v, around) }
    }
    /// Null stays there as null.
    pub fn write_as_is(&self, root: &mut Value, v: Value, around: &Around) {
        match &self.how {
            How::Path(p) if v.is_null() => { put_at(root, p, Value::Bool(false)); let mut at = root; for k in p { at = &mut at[k.as_ref()] } *at = Value::Null }
            How::Path(p) => put_at(root, p, v),
            How::By(_, put) => put(root, v, around),
        }
    }
    pub fn nulls(mut self) -> Place { self.as_is = true; self }
}

fn put_at(root: &mut Value, path: &[Cow<'static, str>], v: Value) {
    let Some((last, up)) = path.split_last() else { return };
    let mut at = root;
    for k in up {
        // Nothing is made only to take something out of it.
        if v.is_null() && at.get(k.as_ref()).is_none() { return }
        at = &mut object(at)[k.as_ref()];
    }
    if v.is_null() { if let Some(o) = at.as_object_mut() { o.shift_remove(last.as_ref()); } } else { object(at).as_object_mut().unwrap().insert(last.to_string(), v); }
}
fn object(v: &mut Value) -> &mut Value { if !v.is_object() { *v = Value::Object(Map::new()) } v }

/// The document a change goes to: the settings for a tool's too.
pub fn change(doc: Doc, tool: Option<i64>, root: &mut Value, f: impl FnOnce(&mut Value)) {
    match doc {
        // Taken off meanwhile: there is nothing to change.
        Doc::Tool => if let Some(e) = tool.and_then(|id| entry_mut(root, id)) { f(e) },
        _ => f(root),
    }
}

/// An entry of a list, by its own number, or by where it stands when it has none.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Which { Id(i64), Nth(usize) }
impl Which {
    pub fn of(v: &Value, i: usize) -> Which { v["id"].as_i64().map_or(Which::Nth(i), Which::Id) }
    pub fn find(self, list: &[Value]) -> Option<usize> { match self { Which::Id(id) => list.iter().position(|v| v["id"] == id), Which::Nth(i) => (i < list.len()).then_some(i) } }
}
/// A field of one entry of the list at `list`. Gone meanwhile: a change of it does nothing.
pub(crate) fn in_list(list: &Place, which: Which, field: &Place) -> Place {
    let (la, fa) = (list.clone(), field.clone());
    let (lb, fb) = (list.clone(), field.clone());
    by(list.doc, move |root, a| {
        let l = la.read(root, a);
        l.as_array().and_then(|l| Some(fa.read(&l[which.find(l)?], a))).unwrap_or(Value::Null)
    }, move |root, v, a| {
        let mut l = lb.read(root, a);
        let Some(i) = l.as_array().and_then(|l| which.find(l)) else { return };
        fb.write(&mut l[i], v, a);
        lb.write(root, l, a);
    })
}
