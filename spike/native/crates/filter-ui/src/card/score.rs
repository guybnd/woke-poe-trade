//! The card of an item the weights decide: where it lands, its ruler, its rank
//! and every part of its score (ScoreCard.vue, ScoreSection.vue).
use super::ItemCard;
use super::rule::lane;
use super::try_drop::step_ink;
use crate::look::*;
use crate::parts::bits::info;
use crate::parts::label::label;
use crate::parts::needle_ruler::{NeedleRuler, needle_at, needle_ruler};
use crate::parts::points_ruler::GEAR_CSS;
use crate::parts::slider::{Range, slider};
use crate::parts::state_chip::{Choice, state_chip};
use crate::parts::{On, on};
use crate::score_card::{self, GROUPS, SHORT, View, bump, group_of, line_range, moved, nearest, set_line, step_to};
use gpui::{AnyElement, App, Context, Window, div, prelude::*, px, relative};
use woke_loot::Str;
use woke_loot::flask_weights as fw;
use woke_loot::style::Patch;
use woke_loot::weight_settings::{BaseMode, Wk, default_mult, pts};
use woke_loot::weights::score::{label as weight_label, points_text, row_in_game};
use woke_ui::widgets::tip;

const LEVEL_HELP: &str = "The highlighted step is what your changes cover.\n- **Rare gear**: every rare: the line and every weight (‹ › on an open score row).\n- **The base**: every rare of it: its rank and Show it.\n- Loot (All loot) changes only on the Loot tab.";
const LEVEL_HELP_FLASK: &str = "The highlighted step is what your changes cover.\n- **Flasks**: every flask: the line.\n- **The base**: every flask of it: its rank.\n- Loot (All loot) changes only on the Loot tab.";
const RANK_HELP: &str = "This base's rank: it adds or takes points for every one of it.\n- Drag the needle on the ruler, or pick a rank on the card.\n- It's the same rank as on Base ranks.";
const MODE_HELP: &str = "What every rare of this base does:\n- **By score**: its score picks the step on the ruler.\n- **Always show**: at least Small, whatever the score.\n- **Always hide**: never shows in maps.";
const LINE_HELP: &str = "Where showing starts, for every one. Under it, it hides.";
const SCORE_HELP: &str = "Rares have no market price, so the filter scores them: each part adds or takes points.\n- +10 is twice as good, -10 half.\n- It shows from the line up; the louder steps start further right.";
const SCORE_ID_HELP: &str = "An identified magic item scores by its mods: each mod on the price check's list of valuable mods adds by its tier.";
const SCORE_IDR_HELP: &str = "An identified rare scores by its base rank plus its mods.\n- Each mod on the price check's list of valuable mods adds by its tier.\n- A mark (quality, fractured...) counts instead of the mods when it's worth more.";
const PARTS_HELP: &str = "Every part of the score. Click one to see all its options.\n- On the top level of the rule path, ‹ › changes an option for every one with it.\n- The base rank's options pick this base's rank.";

/// What Show it can say of a base; None is by its score.
static MODES: [Choice<Option<BaseMode>>; 3] = [
    Choice { value: None, label: "By score", says: "Its score picks the step.", ink: GOLD, sign: '\u{f5c0}' },
    Choice { value: Some(BaseMode::Always), label: "Always show", says: "At least Small, whatever the score.", ink: UP, sign: '\u{f06e}' },
    Choice { value: Some(BaseMode::Off), label: "Always hide", says: "Never shows in maps.", ink: DOWN, sign: '\u{f070}' },
];

/// Points in a tinted pill: green adds, red takes.
pub(super) fn pill(p: f64, struck: bool) -> gpui::Div {
    let r = p.round();
    let (ink, bg) = if r > 0. { (c(0x8fd18a), ca(0x8fd18a, 0.12)) } else if r < 0. { (c(0xe08a8a), ca(0xe08a8a, 0.12)) } else { (FAINT, ca(0, 0.)) };
    div().flex().flex_none().justify_end().min_w(px(38.)).px(px(6.)).rounded_full().num(XS).text_color(ink).bg(bg).when(struck, |d| d.line_through()).child(points_text(p))
}

impl ItemCard {
    fn set_base_rank(&mut self, v: Option<Str>, to: Wk, cx: &mut Context<Self>) {
        let Some(base) = v else { return };
        if self.row.is_some() { return self.set_rank(to, cx) }
        self.weights(cx, move |_, _, w| {
            let mut plain = w.clone();
            plain.ranks.retain(|r| r.0 != base);
            w.set_rank(&base, fw::rank(&plain, &base), to);
        });
    }
    pub(super) fn score_body(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let (Some(x), Some(f)) = (self.found.clone(), self.facts().cloned()) else { return div().into_any_element() };
        let Some(rule) = x.rule.clone() else { return div().into_any_element() };
        let flask = self.score.as_ref().and_then(|v| v.flask);
        // The line moves with its slider before it is let go.
        let (lo, hi) = line_range();
        let line = self.score.as_ref().map_or(0., |v| v.line.round());
        let set: On<f64> = { let me = cx.entity().downgrade(); on(move |p: f64, _, cx: &mut App| { let _ = me.update(cx, |this, cx| this.weights(cx, |c, level, w| set_line(c, w, flask, p, level))); }) };
        let (now, track) = slider("score-line", line, Range { min: lo, max: hi, step: 1. }, false, set, window, cx);
        let (w, fresh) = {
            let filter = self.p.filter.read(cx);
            let w = filter.cfg.presets.weights.clone();
            let fresh = filter.ctx().filter(|_| now != line).and_then(|c| score_card::view(&c, &w, filter.level(), &f, &rule, &self.mods, Some(now)));
            (w, fresh)
        };
        let Some(v) = fresh.or_else(|| self.score.clone()) else { return div().into_any_element() };
        let v = &v;

        let base = v.base.clone();
        let on_base = self.on_base && base.is_some();
        let mode = base.as_ref().and_then(|b| w.bases.iter().find(|x| x.0 == *b)).map(|x| x.1);
        let by_score = mode.is_none();
        let drags = on_base && by_score && v.lanes.len() > 1;
        let held = if drags { needle_at("score", window, cx).and_then(|p| nearest(&v.lanes, p)).cloned() } else { None };
        let (rank, score, raw) = held.as_ref().map_or((v.rank, v.pts, v.step), |l| (Some(l.rank), l.pts, l.step));
        let step = match mode { Some(BaseMode::Off) => 0, Some(BaseMode::Always) => raw.max(1), None => raw };
        let was = match (&v.row, &base) {
            (Some(r), _) => r.was,
            (None, Some(b)) if flask.is_some() && w.ranks.iter().any(|r| r.0 == *b) => { let mut p = w.clone(); p.ranks.retain(|r| r.0 != *b); Some(fw::rank(&p, b)) }
            _ => None,
        };

        // ---- the name ----
        let rarity = f.rarity.as_deref().unwrap_or("Normal").to_lowercase();
        let level = f.item_level.map_or("?".into(), |n| n.to_string());
        let meta = if flask.is_some() { format!("flask · quality {}% · ilvl {level}", f.quality.unwrap_or(0.)) }
            else if v.id { format!("{} · identified · ilvl {level}", f.base_type.as_deref().unwrap_or(&f.name)) }
            else { format!("{rarity} · ilvl {level}{}", f.unidentified_item_tier.filter(|t| *t > 0.).map_or(String::new(), |t| format!(" · drop tier {t}"))) };
        let ranked = v.rank.map(|k| {
            let b = base.clone();
            div().flex().items_center().gap(px(4.)).child("·").child(div().semibold().text_color(c(0xf3d48a)).child(k.label())).child("base").child(info("rank-help", RANK_HELP))
                .children(was.map(|k| div().id("rank-back").text_color(c(0xf3d48a)).cursor_pointer().child("↺").tooltip(tip(format!("Back to {}", k.label()))).on_click(cx.listener(move |this, _, _, cx| this.set_base_rank(b.clone(), k, cx)))))
        });
        let go = self.go_button(cx);
        let head = div().flex().items_start().gap(px(8.)).child(div().flex_1().min_w_0().child(div().truncate().label(MD).text_color(RARE).child(f.name.to_string())).child(div().flex().flex_wrap().items_center().gap(px(4.)).num(XS).text_color(DIM).child(meta).children(ranked))).children(go);

        // ---- the rule's path, and what this level changes ----
        let crumb = |id: &'static str, words: String, lit: bool| div().id(id).px(px(7.)).py(px(1.)).border_1().rounded(px(2.)).cursor_pointer().child(words)
            .map(|d| if lit { d.border_color(c(0xf3d48a)).bg(ca(0xe0b860, 0.16)).text_color(c(0xf3d48a)).semibold() } else { d.border_color(ca(0, 0.)).text_color(c(0xe0b860)).hover(|s| s.border_color(c(0xe0b860))) });
        let path = div().flex().flex_wrap().items_center().gap(px(5.)).num(SM)
            .child(div().id("all").flex().items_center().gap(px(4.)).px(px(7.)).py(px(1.)).border_1().border_dashed().border_color(LINE).rounded(px(2.)).text_color(DIM).child(icon('\u{f023}', px(9.))).child("All loot").tooltip(tip("All loot: its steps and Strictness change on the Loot tab")))
            .child("›").child(crumb("every", if flask.is_some() { "Flasks" } else { "Rare gear" }.into(), !on_base).on_click(cx.listener(|this, _, _, cx| { this.on_base = false; cx.notify() })))
            .children(base.clone().map(|b| div().flex().items_center().gap(px(5.)).child("›").child(crumb("base", b.to_string(), on_base).on_click(cx.listener(|this, _, _, cx| { this.on_base = true; cx.notify() })))))
            .child(info("level-help", if flask.is_some() { LEVEL_HELP_FLASK } else { LEVEL_HELP }));
        let control = if !on_base {
            Some(div().flex().items_center().gap(px(8.)).num(XS).child(if flask.is_some() { "Flask line" } else { "Line" }).child(info("line-help", LINE_HELP)).child(div().flex().flex_1().child(track)).child(div().flex().w(px(30.)).justify_end().child(points_text(now))))
        } else if flask.is_none() && rarity == "rare" {
            let (me, b) = (cx.entity().downgrade(), base.clone().unwrap_or_default());
            let set = on(move |to: Option<BaseMode>, _: &mut Window, cx: &mut App| { let b = b.clone(); let _ = me.update(cx, |this, cx| this.weights(cx, move |_, _, w| { w.bases.retain(|x| x.0 != b); if let Some(m) = to { w.bases.push((b, m)) } })); });
            Some(div().flex().items_center().gap(px(8.)).num(XS).child(state_chip("show-it", "Show it", Some(mode), &MODES, mode.is_some(), &self.p.popups, set)).child(info("mode-help", MODE_HELP)))
        } else { None };

        // ---- where it lands ----
        let words = v.parts.iter().map(|p| format!("{}: {}", p.name, p.says)).collect::<Vec<_>>().join("\n");
        let look = if step > 0 { rule.look.clone() } else { Patch::default() };
        let shown = div().id("label").flex().items_center().gap(px(8.)).child(label(base.as_deref().unwrap_or(&f.name).to_string(), &look, 1.05, step == 0))
            .child(div().label(LG).whitespace_nowrap().text_color(step_ink(step)).child(if step > 0 { format!("Shows · {}", SHORT[step as usize]) } else { "Hidden".into() })).when(!words.is_empty(), |d| d.tooltip(tip(words)));
        let score_help = if !v.id { SCORE_HELP } else if v.rank.is_some() { SCORE_IDR_HELP } else { SCORE_ID_HELP };
        let status = div().flex().items_center().gap(px(8.)).child(shown).child(div().flex_1()).child(div().flex().items_center().gap(px(4.)).num(SM).child(div().semibold().child(format!("{} pts", points_text(score)))).child(div().text_color(DIM).child("score")).child(info("score-help", score_help)));

        let drop_at: Option<On<f64>> = drags.then(|| { let (me, lanes, b, now) = (cx.entity().downgrade(), v.lanes.clone(), base.clone(), v.rank); on(move |p: f64, _: &mut Window, cx: &mut App| if let Some(l) = nearest(&lanes, p).filter(|l| Some(l.rank) != now) { let (k, b) = (l.rank, b.clone()); let _ = me.update(cx, |this, cx| this.set_base_rank(b, k, cx)); }) });
        let decides = v.decides(mode, rank, raw).map(|t| div().flex().items_center().gap(px(6.)).num(XS).px(px(6.)).py(px(3.)).border_l_3().border_color(c(0xe0b860)).bg(ca(0xe0b860, 0.08)).child(div().px(px(4.)).rounded(px(2.)).bg(c(0xe0b860)).text_color(c(0)).child("DECIDES")).child(t));
        let lanes = (on_base && v.lanes.len() > 1).then(|| div().flex().flex_wrap().gap(px(3.)).children(v.lanes.iter().map(|l| {
            let (k, b) = (l.rank, base.clone());
            lane(format!("rank-{}", k.as_str()), l.label, Some(GEAR_CSS[l.step as usize]), Some(k) == rank).tooltip(tip(format!("{}: lands {} ({})", l.label, SHORT[l.step as usize], points_text(l.pts)))).on_click(cx.listener(move |this, _, _, cx| this.set_base_rank(b.clone(), k, cx)))
        })));

        // ---- the parts ----
        let (rank_pts, line_pts) = v.fit();
        let mut list = div().flex().flex_col().gap(px(1.)).px(px(6.)).py(px(4.)).bg(PANEL_2).rounded(px(2.)).child(div().flex().items_center().gap(px(4.)).num(XS).text_color(FAINT).child("SCORE").child(info("parts-help", PARTS_HELP)));
        if let Some(k) = v.rank {
            list = list.child(self.part_row(0, '\u{f3ed}', k.label().into(), if flask.is_some() { "Flask rank" } else { "Base rank" }.into(), None, rank_pts, true, Some(k), String::new(), cx));
            if self.section.is_some_and(|s| woke_loot::weight_settings::RANKS.contains(&s)) { list = list.child(self.section_rows(k, v, on_base, cx)) }
        }
        if v.id && self.mods.is_empty() { list = list.child(div().num(XS).text_color(WARN).child("No mod names in the copied item: copy it with Ctrl+Alt+C.")) }
        for (i, (l, p)) in v.lines.iter().zip(line_pts).enumerate() {
            let opens = l.key.filter(|_| l.opens);
            list = list.child(self.part_row(i + 1, l.sign, l.label.clone(), l.group.clone(), l.hint.clone(), p, l.counts || l.key.is_none() && !v.id, opens, l.title.clone(), cx));
            if let Some(k) = opens.filter(|k| self.section == Some(*k)) { list = list.child(self.section_rows(k, v, on_base, cx)) }
        }
        list = list.child(div().flex().items_center().gap(px(6.)).mt(px(3.)).pt(px(3.)).border_t_1().border_color(LINE).num(SM).child(div().flex_1().child("Total")).child(pill(v.pts, false)));
        let mult = w.mult;
        if let Some(t) = self.mult.as_ref().and_then(|b| moved(b, &mult)) {
            list = list.child(div().flex().flex_wrap().num(XS).text_color(DIM).child(format!("{t}, for every rare with it. ")).child(div().id("mult-back").text_color(c(0xf3d48a)).cursor_pointer().child("Undo").on_click(cx.listener(|this, _, _, cx| if let Some(m) = this.mult { this.weights(cx, move |_, _, w| w.mult = m) }))));
        }
        let ruler = NeedleRuler { id: "score", pts: score, line: v.line, loud: v.loud, step };
        let tabs = self.can_try().then(|| self.tabs(step == 0, cx));
        let ruler = needle_ruler(ruler, drop_at, window, cx);
        div().flex().flex_none().flex_col().gap(px(7.)).px(px(12.)).py(px(10.)).child(head).children(tabs)
            .child(div().flex().flex_col().gap(px(6.)).px(px(8.)).py(px(6.)).border_1().border_color(LINE).rounded(px(2.)).bg(ca(0, 0.18)).child(path).children(control))
            .child(status).child(ruler).children(decides).children(lanes).child(list).into_any_element()
    }
    #[allow(clippy::too_many_arguments)]
    fn part_row(&self, i: usize, sign: char, name: String, group: String, hint: Option<String>, p: f64, counts: bool, opens: Option<Wk>, title: String, cx: &mut Context<Self>) -> AnyElement {
        let open = opens.is_some() && self.section == opens;
        div().id(("part", i)).flex().items_center().gap(px(6.)).px(px(2.)).num(SM).line_height(relative(1.6)).when(!counts, |d| d.opacity(0.5))
            .child(div().flex().flex_none().w(px(14.)).justify_center().text_color(FAINT).child(icon(sign, XS)))
            .child(div().flex_1().min_w_0().flex().items_center().gap(px(5.)).child(div().flex_none().child(name)).child(div().min_w_0().truncate().num(XS).text_color(FAINT).child(format!("· {group}"))).children(hint.map(|h| div().flex_none().num(XS).text_color(DIM).child(h)))
                .when(opens.is_some(), |d| d.child(icon(if open { '\u{f0d7}' } else { '\u{f0da}' }, XS).text_color(FAINT))))
            .child(pill(p, !counts)).when(!title.is_empty(), |d| d.tooltip(tip(title)))
            .when_some(opens, |d, k| d.cursor_pointer().hover(|s| s.bg(ca(0xffffff, 0.04))).on_click(cx.listener(move |this, _, _, cx| { this.section = if this.section == Some(k) { None } else { Some(k) }; cx.notify() }))).into_any_element()
    }
    /// Every option of a part's kind, this item's lit.
    fn section_rows(&self, k: Wk, v: &View, on_base: bool, cx: &mut Context<Self>) -> AnyElement {
        let filter = self.p.filter.read(cx);
        let Some(ctx) = filter.ctx() else { return div().into_any_element() };
        let (mult, dflt) = (filter.cfg.presets.weights.mult, default_mult(filter.game));
        let ranks = std::ptr::eq(group_of(k), &GROUPS[0]);
        let flask = v.flask.map(|s| filter.cfg.presets.weights.flasks.get(s).clone());
        let keys: Vec<Wk> = if flask.is_some() && ranks { score_card::FLASK_RANKS.to_vec() } else { group_of(k).rows.iter().copied().filter(|k| row_in_game(&ctx, *k)).collect() };
        let keys: Vec<_> = keys.into_iter().map(|k| (k, weight_label(&ctx, k).to_string())).collect();
        let picks = ranks && on_base;
        // Flask ranks have points of their own, changed on the Flasks page.
        let edits = !on_base && !(ranks && flask.is_some());
        let rows = keys.into_iter().map(|(r, name)| {
            let (p, d) = flask.as_ref().filter(|_| ranks).map_or((pts(mult[r]), pts(dflt[r])), |f| { let p = pts(score_card::flask_rank(f, r)); (p, p) });
            let mine = v.rank == Some(r) || v.lines.iter().any(|l| l.key == Some(r) && l.counts);
            let arrow = |id: &'static str, sign: &'static str, up: bool, cx: &mut Context<Self>| { let can = step_to(&mult, r, up).is_some(); div().id(id).w(px(16.)).flex().justify_center().text_color(c(0xf3d48a)).child(sign).when(!can, |d| d.opacity(0.3)).when(can, |d| d.cursor_pointer().on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.weights(cx, move |_, _, w| bump(&mut w.mult, r, up)) }))) };
            let (less, more) = if edits { (Some(arrow("less", "‹", false, cx)), Some(arrow("more", "›", true, cx))) } else { (None, None) };
            let b = v.base.clone();
            div().id(gpui::SharedString::from(format!("opt-{}", r.as_str()))).flex().items_center().gap(px(4.)).px(px(6.)).num(XS).line_height(relative(1.6)).rounded(px(2.)).when(mine, |d| d.bg(ca(0xe0b860, 0.16)).text_color(c(0xf3d48a)))
                .child(div().flex_1().child(name.clone())).children(less).child(div().flex().w(px(34.)).justify_end().when(p.round() != d.round(), |x| x.text_color(GOLD_HI).semibold()).child(points_text(p))).children(more)
                .tooltip(tip(format!("{name}: {} (default {})", points_text(p), points_text(d)))).when(picks, |d| d.cursor_pointer().hover(|s| s.bg(ca(0xffffff, 0.06))).on_click(cx.listener(move |this, _, _, cx| this.set_base_rank(b.clone(), r, cx))))
        }).collect::<Vec<_>>();
        div().flex().flex_col().ml(px(20.)).mb(px(4.)).pl(px(4.)).border_l_1().border_color(LINE_STRONG).children(rows).into_any_element()
    }
}
