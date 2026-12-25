//! Your rules: the list on the left, first one wins, and what makes and looks
//! after the picked one on the right (OwnRulesPage.vue, RuleBuilder.vue).
use woke_ui::places::Placed as _;
use super::PageCx;
use crate::drops::{self, Catch};
use crate::look::*;
use crate::parts::bits::{NONE, empty, ghost, icon_button, info, slide};
use crate::parts::choose::{adder, choose, number_box, segmented, select};
use crate::parts::item::name_tip;
use crate::parts::label::{extras, label};
use crate::parts::popup::{Entry, item, menu};
use crate::parts::style_editor::{Edits, StyleEditor, style_editor};
use crate::parts::on;
use crate::rules::{self, Known};
use crate::store;
use gpui::{AnyElement, AnyView, App, Context, Entity, MouseButton, MouseDownEvent, SharedString, Subscription, Task, Window, div, prelude::*, px};
use std::sync::Arc;
use woke_loot::doc::{Cond, Visibility};
use woke_loot::own_rules::{Input, OwnRule};
use woke_loot::style::Patch;
use woke_loot::{Str, js};
use woke_ui::text_input::{Field, FieldEvent, well};
use woke_ui::widgets::{chip, tip};

pub fn view(p: &PageCx, window: &mut Window, cx: &mut App) -> AnyView { let p = p.clone(); cx.new(|cx| Rules::new(p, window, cx)).into() }

/// What the filter as it is says: worked out off the window's thread.
#[derive(Default)]
struct Read { known: Known, classes: Arc<Vec<Str>>, bases: Arc<Vec<Str>>, ruthless: bool }
pub struct Rules {
    p: PageCx,
    picked: Option<f64>,
    read: Read,
    read_of: usize,
    /// Of the picked rule, in the build it was counted in.
    caught: Option<(f64, Catch)>,
    done: Option<(usize, Option<f64>)>,
    job: Option<Task<()>>,
    name: Entity<Field>,
    _heard: Subscription,
}
impl Rules {
    fn new(p: PageCx, window: &mut Window, cx: &mut Context<Self>) -> Rules {
        cx.observe(&p.filter, |this, _, cx| { this.look(cx); this.named_again(cx) }).detach();
        let name = cx.new(|cx| Field::new("", window, cx));
        let heard = cx.subscribe(&name, |this: &mut Rules, f, e: &FieldEvent, cx| match (e, this.picked) {
            (FieldEvent::Changed, Some(id)) => {
                let v = rules::clean(f.read(cx).text());
                if !v.is_empty() { this.p.filter.update(cx, |x, cx| x.edit_growing(&format!("name-{id}"), cx, |c| if let Some(r) = c.rules.iter_mut().find(|r| r.id == id) { r.name = v.into() })) }
            }
            (FieldEvent::Focus | FieldEvent::Blur, _) => {
                this.p.filter.update(cx, |x, _| x.grown_up());
                if matches!(e, FieldEvent::Blur) { this.named(cx) }
            }
            _ => {}
        });
        let mut out = Rules { picked: p.filter.read(cx).cfg.rules.first().map(|r| r.id), p, read: Read::default(), read_of: 0, caught: None, done: None, job: None, name, _heard: heard };
        out.look(cx);
        out.named(cx);
        out
    }
    fn look(&mut self, cx: &mut Context<Self>) {
        cx.notify();
        let f = self.p.filter.read(cx);
        if self.picked.is_some_and(|id| !f.cfg.rules.iter().any(|r| r.id == id)) { self.picked = None }
        let Some(job) = f.job() else { return };
        let key = (f.stamp().1, self.picked);
        if self.done == Some(key) { return }
        let fresh = self.read_of != key.0;
        self.done = Some(key);
        let picked = self.picked;
        let work = cx.background_spawn(async move {
            let doc = &job.built.doc;
            let caught = picked.map(|id| (id, drops::caught(&job.ctx(), doc, &format!("r{}", js::num(id)))));
            let read = fresh.then(|| {
                let known = Known::of(doc);
                Read { classes: Arc::new(known.classes.clone()), bases: Arc::new(known.bases.clone()), known, ruthless: doc.ruthless }
            });
            (caught, read)
        });
        // A newer one takes its place: the last build's words are the ones kept.
        self.job = Some(cx.spawn(async move |this, cx| {
            let (caught, read) = work.await;
            let _ = this.update(cx, |this, cx| { this.caught = caught; if let Some(r) = read { (this.read, this.read_of) = (r, key.0) } cx.notify() });
        }));
    }
    fn pick(&mut self, id: Option<f64>, cx: &mut Context<Self>) {
        self.picked = id;
        self.named(cx);
        self.look(cx);
    }
    /// The name box follows the picked rule.
    fn named(&self, cx: &mut Context<Self>) {
        let n = self.p.filter.read(cx).cfg.rules.iter().find(|r| Some(r.id) == self.picked).map(|r| r.name.to_string()).unwrap_or_default();
        self.name.update(cx, |f, cx| f.set(n, cx));
    }
    /// The same after an undo; what is being typed stays.
    fn named_again(&self, cx: &mut Context<Self>) {
        let typed = rules::clean(self.name.read(cx).text());
        if !typed.is_empty() && self.p.filter.read(cx).cfg.rules.iter().any(|r| Some(r.id) == self.picked && *r.name != *typed) { self.named(cx) }
    }
    fn change(&self, id: f64, cx: &mut Context<Self>, f: impl FnOnce(&mut OwnRule)) { self.p.filter.update(cx, |x, cx| x.edit(cx, |c| if let Some(r) = c.rules.iter_mut().find(|r| r.id == id) { f(r) })) }
    fn add(&mut self, cx: &mut Context<Self>) {
        let list = &self.p.filter.read(cx).cfg.rules;
        let r = rules::new_rule(rules::next_id(list, store::now()), list.len() + 1);
        let id = r.id;
        self.p.filter.update(cx, |f, cx| f.edit_saying("New rule at the top of your filter", cx, |c| c.rules.insert(0, r)));
        self.pick(Some(id), cx);
    }
    fn remove(&mut self, id: f64, cx: &mut Context<Self>) {
        let Some(name) = self.p.filter.read(cx).cfg.rules.iter().find(|r| r.id == id).map(|r| r.name.clone()) else { return };
        self.p.filter.update(cx, |f, cx| f.edit_saying(format!("Deleted {name}"), cx, |c| c.rules.retain(|r| r.id != id)));
        if self.picked.is_none_or(|p| p == id) { let first = self.p.filter.read(cx).cfg.rules.first().map(|r| r.id); self.pick(first, cx) }
    }
    fn shift(&self, id: f64, by: isize, cx: &mut Context<Self>) {
        self.p.filter.update(cx, |f, cx| {
            let list = &f.cfg.rules;
            let Some(i) = list.iter().position(|r| r.id == id) else { return };
            let Some(j) = i.checked_add_signed(by).filter(|j| *j < list.len()) else { return };
            f.edit(cx, |c| c.rules.swap(i, j));
        });
    }
    fn copy(&mut self, id: f64, cx: &mut Context<Self>) {
        let list = &self.p.filter.read(cx).cfg.rules;
        let Some(r) = list.iter().find(|r| r.id == id) else { return };
        let new = OwnRule { id: rules::next_id(list, store::now()), name: format!("{} (copy)", r.name).into(), ..r.clone() };
        let id = new.id;
        self.p.filter.update(cx, |f, cx| f.edit(cx, |c| c.rules.push(new)));
        self.pick(Some(id), cx);
    }
    fn menu(&self, r: &OwnRule, e: &MouseDownEvent, cx: &mut Context<Self>) {
        let (me, id, is_on, pop) = (cx.entity(), r.id, r.on, self.p.popups.clone());
        self.p.popups.update(cx, |p, cx| p.show("rule-menu", e.position, cx, move |_, _| {
            let act = |f: fn(&mut Rules, f64, &mut Context<Rules>)| { let me = me.clone(); on(move |(), _: &mut Window, cx: &mut App| me.update(cx, |this, cx| f(this, id, cx))) };
            menu(&pop, vec![
                item(if is_on { "Switch off" } else { "Switch on" }, act(|this, id, cx| this.change(id, cx, |r| r.on = !r.on))).sign(if is_on { '\u{f204}' } else { '\u{f205}' }).into(),
                item("Move up (wins over the ones below)", act(|this, id, cx| this.shift(id, -1, cx))).sign('\u{f062}').into(),
                item("Move down", act(|this, id, cx| this.shift(id, 1, cx))).sign('\u{f063}').into(),
                item("Duplicate", act(|this, id, cx| this.copy(id, cx))).sign('\u{f24d}').into(),
                Entry::Line,
                item("Remove", act(|this, id, cx| this.remove(id, cx))).sign('\u{f1f8}').ink(DOWN).into(),
            ])
        }));
    }

    fn list(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let f = self.p.filter.read(cx);
        let (ctx, kinds) = (f.ctx(), rules::kinds(f.poe2()));
        let rows: Vec<AnyElement> = f.cfg.rules.iter().enumerate().map(|(i, r)| {
            let wrong = ctx.as_ref().and_then(|c| rules::problem(c, &self.read.known, r, kinds));
            let text = base_of(r).unwrap_or_else(|| r.name.clone());
            let lit = self.picked == Some(r.id);
            let off = !r.on || wrong.is_some();
            let told = woke_ui::places::word(|| format!("rule {}: {}", if off { "struck" } else { "fine" }, r.name));
            let says = match wrong { Some(w) => div().text_color(WARN).child(w), None => div().text_color(DIM).child(format!("{}{}", if r.on { "" } else { "off · " }, rules::summary(kinds, r))) };
            let (id, own) = (r.id, r.clone());
            div().placed(i).flex().flex_none().items_center().gap(px(10.)).px(px(8.)).py(px(6.)).border_1().rounded(px(2.)).cursor_pointer().bg(if lit { ACCENT_SOFT } else { PANEL_2 }).border_color(if lit { LINE_STRONG } else { NONE })
                .when(!lit, |d| d.hover(|s| s.border_color(LINE))).when(off, |d| d.opacity(0.5).line_through())
                .child(div().placed("name").w(px(128.)).flex_none().truncate().num(SM).text_color(DIM).child(r.name.to_string()).tooltip(tip(r.name.to_string())))
                .child(div().w(px(176.)).flex_none().overflow_hidden().flex().items_center().gap(px(6.)).child(label(text.to_string(), &r.patch, 1., r.visibility == Visibility::Hide)).when(r.visibility != Visibility::Hide, |d| d.child(extras(&r.patch, &self.p.filter))))
                .child(says.flex_1().min_w_0().truncate().num(XS)).children(told)
                .on_click(cx.listener(move |this, _, _, cx| this.pick(Some(id), cx)))
                .on_mouse_down(MouseButton::Right, cx.listener(move |this, e: &MouseDownEvent, _, cx| this.menu(&own, e, cx)))
                .into_any_element()
        }).collect();
        let none = rows.is_empty();
        div().placed("rules").flex_1().min_w_0().h_full().overflow_y_scroll().p(px(8.)).flex().flex_col().gap(px(4.))
            .child(div().flex().flex_none().items_center().gap(px(8.)).pb(px(4.)).child(div().label(LG).text_color(FG).child("Your rules")).child(div().num(XS).text_color(FAINT).child("top of the filter, first one wins")).child(div().flex_1())
                .child(ghost("new").child(icon('\u{f067}', XS)).child("New rule").tooltip(tip("Make a rule from any conditions, ahead of everything else")).on_click(cx.listener(|this, _, _, cx| this.add(cx)))))
            .when(none, |d| d.child(empty("No rules of your own yet. Make one to show, hide or restyle anything by its conditions.")))
            .children(rows)
    }

    fn condition(&self, r: &OwnRule, i: usize, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let (id, cond) = (r.id, &r.conditions[i]);
        let f = self.p.filter.read(cx);
        let kinds = rules::kinds(f.poe2());
        let (name, input) = (rules::name(kinds, &cond.key), rules::input(kinds, &cond.key));
        let me = cx.entity();
        let edit = move |f: Box<dyn FnOnce(&mut Cond)>, cx: &mut App| me.update(cx, |this, cx| this.change(id, cx, |r| if let Some(c) = r.conditions.get_mut(i) { f(c) }));
        let pops = &self.p.popups;
        let key = |k: &str| format!("rule-{}-{i}-{}-{k}", js::num(id), cond.key);
        let set_op = { let edit = edit.clone(); on(move |op: Str, _: &mut Window, cx: &mut App| edit(Box::new(move |c| c.op = op), cx)) };
        let set_value = { let edit = edit.clone(); on(move |v: Str, _: &mut Window, cx: &mut App| edit(Box::new(move |c| c.values = vec![v]), cx)) };
        let op: Str = if cond.op.is_empty() { "==".into() } else { cond.op.clone() };
        let first: Str = cond.first().into();
        let same = |all: &[&str]| all.iter().map(|v| (Str::from(*v), SharedString::from(v.to_string()))).collect::<Vec<_>>();
        let line = || div().flex().flex_wrap().items_center().gap(px(4.));
        let value: AnyElement = match input {
            Input::List => {
                let is_base = cond.key == "BaseType";
                let bad: Vec<&str> = match f.ctx() {
                    Some(cx) if is_base => cond.values.iter().filter(|v| !self.read.known.base(&cx, v)).map(|v| v.as_str()).collect(),
                    _ if cond.key == "Class" => cond.values.iter().filter(|v| !self.read.known.class(v)).map(|v| v.as_str()).collect(),
                    _ => vec![],
                };
                let bad = (!bad.is_empty()).then(|| format!("Check the spelling of {}: the game refuses a whole filter over a name it doesn't know.", bad.join(", ")));
                let chips: Vec<AnyElement> = cond.values.iter().enumerate().map(|(n, v)| {
                    let (edit, gone) = (edit.clone(), v.clone());
                    chip(n, false).text_color(FG).child(v.to_string()).child(icon('\u{f00d}', XS).text_color(FAINT))
                        .map(|d| if is_base { d.tooltip(name_tip(&self.p.filter, v.to_string(), "normal", Some(format!("Click to remove {v}")))) } else { d.tooltip(tip(format!("Remove {v}"))) })
                        .on_click(move |_, _, cx| { let gone = gone.clone(); edit(Box::new(move |c| c.values.retain(|x| *x != gone)), cx) }).into_any_element()
                }).collect();
                let (hint, names) = match cond.key.as_str() { "Class" => ("Add a class…", self.read.classes.clone()), "HasExplicitMod" => ("Add a mod name…", Arc::default()), _ => ("Add a base type…", self.read.bases.clone()) };
                // Its names come with the first read of the filter.
                let id = key(if names.is_empty() { "add0" } else { "add" });
                let add = adder(id, hint, names, pops, on(move |v: String, _, cx| { let v = Str::from(rules::clean(&v)); if !v.is_empty() { edit(Box::new(move |c| if !c.has(&v) { c.values.push(v) }), cx) } }), window, cx);
                div().flex().flex_col().gap(px(4.)).when(!chips.is_empty(), |d| d.child(line().children(chips))).child(add).children(bad.map(|b| div().num(XS).text_color(WARN).child(b))).into_any_element()
            }
            Input::Number(min, max) => {
                let n = js::number(&first);
                let put = set_value.clone();
                line().child(choose(key("op"), &op, same(&rules::NUMBER_OPS), pops, set_op).w(px(56.)))
                    .child(number_box(key("n"), woke_ui::steps::Steps::within(min, max).at(if n.is_finite() { n } else { 0. }), 80., on(move |n: f64, w, cx| put(js::num(js::round(n)), w, cx)), window, cx)).into_any_element()
            }
            Input::Rarity => line().child(choose(key("op"), &op, rules::RARITY_OPS.iter().map(|(v, l)| (Str::from(*v), SharedString::from(*l))).collect(), pops, set_op).w(px(104.)))
                .child(choose(key("rarity"), &first, same(&rules::RARITIES), pops, set_value).w(px(96.))).into_any_element(),
            Input::Bool => line().child(segmented(SharedString::from(key("yes")), first == "True", &[(true, "Yes", None, GOLD_HI), (false, "No", None, GOLD_HI)], on(move |yes, w, cx| set_value(if yes { "True" } else { "False" }.into(), w, cx)))).into_any_element(),
            Input::Tier(..) => line().children(rules::ITEM_TIERS.map(|t| {
                let (lit, edit) = (rules::tier_lit(&op, js::number(&first), t), edit.clone());
                div().placed(t as usize).w(px(32.)).py(px(2.)).flex().justify_center().border_1().num(SM).cursor_pointer().child(format!("T{t}"))
                    .map(|d| if lit { d.bg(ACCENT).border_color(ACCENT).text_color(c(0x14100a)).semibold() } else { d.bg(PANEL_2).border_color(LINE).text_color(DIM).hover(|s| s.border_color(LINE_STRONG).text_color(FG)) })
                    .tooltip(tip(if t == 5 { "Tier 5 only".into() } else { format!("Tier {t} and up") }))
                    .on_click(move |_, _, cx| edit(Box::new(move |c| { c.op = ">=".into(); c.values = vec![Str::from(t.to_string())] }), cx))
            })).into_any_element(),
            Input::Influence => line().child(choose(key("inf"), &first, same(&[&["None"][..], &rules::INFLUENCES].concat()), pops, set_value).w(px(110.))).into_any_element(),
        };
        div().placed(i).flex().items_start().gap(px(6.)).py(px(4.)).border_b_1().border_color(LINE_SOFT)
            .child(div().w(px(88.)).flex_none().pt(px(4.)).num(XS).text_color(DIM).child(name.clone())).child(div().flex_1().min_w_0().child(value))
            .child(icon_button("gone", '\u{f00d}', format!("Remove {name}")).on_click(cx.listener(move |this, _, _, cx| this.change(id, cx, |r| if i < r.conditions.len() { r.conditions.remove(i); }))))
            .into_any_element()
    }

    fn builder(&self, r: &OwnRule, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let id = r.id;
        let poe2 = self.p.filter.read(cx).poe2();
        let kinds = rules::kinds(poe2);
        let heading = |t: &'static str| div().pt(px(8.)).label(MD).text_color(GOLD).child(t);
        let conditions: Vec<AnyElement> = (0..r.conditions.len()).map(|i| self.condition(r, i, window, cx)).collect();
        let me = cx.entity();
        let left = rules::addable(kinds, r);
        let more = select("add-condition", "+ condition…", &self.p.popups, {
            let me = me.clone();
            move |pop| menu(pop, left.iter().map(|(key, name)| {
                let (me, key) = (me.clone(), *key);
                item(*name, on(move |(), _: &mut Window, cx: &mut App| me.update(cx, |this, cx| this.change(id, cx, |r| r.conditions.push(rules::new_condition(kinds, key)))))).into()
            }).collect())
        });
        let wrong = self.p.filter.read(cx).ctx().and_then(|c| rules::problem(&c, &self.read.known, r, kinds));
        let line = match (wrong, &self.caught) {
            (Some(w), _) => div().flex().gap(px(5.)).text_color(WARN).child(icon('\u{f071}', XS)).child(div().flex_1().min_w_0().child(format!("{w}. The rule is left out until then."))),
            (None, Some((of, c))) if *of == id => div().text_color(DIM).child(format!("Catches {} of {} test items {}{}.", c.count, c.total, if poe2 { "at area level 80" } else { "at T16" }, if c.examples.is_empty() { String::new() } else { format!(": {}", c.examples.join(", ")) })),
            _ => div().text_color(DIM).child("…"),
        };
        let (a, b) = (me.clone(), me);
        let look = style_editor(StyleEditor {
            visibility: r.visibility, ruthless: self.read.ruthless, ..StyleEditor::new(Edits::Rule, format!("rule-{}", js::num(id)), base_of(r).unwrap_or_else(|| r.name.clone()).to_string(), r.patch.clone())
        }, &self.p.filter, &self.p.popups,
            on(move |p: Patch, _, cx| a.update(cx, |this, cx| this.change(id, cx, |r| r.patch = r.patch.clone().under(&p)))),
            on(move |v, _, cx| b.update(cx, |this, cx| this.change(id, cx, |r| r.visibility = v))), window, cx);
        let focused = self.name.read(cx).is_focused(window);
        let is_on = r.on;
        div().flex().flex_col().gap(px(6.))
            .child(div().flex().items_center().gap(px(8.)).child(well(focused).flex().flex_1().min_w_0().items_center().h(woke_ui::look::tall(24.)).px(px(7.)).child(div().flex_1().min_w_0().child(self.name.clone())))
                .child(slide("on", is_on).tooltip(tip(if is_on { "Switch this rule off" } else { "Switch it on" })).on_click(cx.listener(move |this, _, _, cx| this.change(id, cx, |r| r.on = !is_on))))
                .child(icon_button("remove", '\u{f1f8}', "Remove this rule").on_click(cx.listener(move |this, _, _, cx| this.remove(id, cx))))
                .child(info("first", "Goes above every other rule, so it wins for every item it catches.")))
            .child(heading("When the item is")).children(conditions).child(div().flex().child(more)).child(line.num(XS))
            .child(heading("Show it like")).child(look).into_any_element()
    }
}
fn base_of(r: &OwnRule) -> Option<Str> { r.conditions.iter().find(|c| c.key == "BaseType")?.values.first().cloned() }

impl Render for Rules {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let picked = self.p.filter.read(cx).cfg.rules.iter().find(|r| Some(r.id) == self.picked).cloned();
        let side = match picked { Some(r) => self.builder(&r, window, cx), None => empty("Pick a rule to change it, or make a new one.").into_any_element() };
        div().flex().size_full().min_h_0().child(self.list(cx))
            .child(div().placed("builder").w(px(384.)).flex_none().h_full().overflow_y_scroll().border_l_1().border_color(LINE).p(px(10.)).flex().flex_col().child(side))
    }
}
