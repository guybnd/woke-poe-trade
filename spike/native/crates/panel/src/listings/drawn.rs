//! How the listings are drawn: the bar over them, each line, how wide its columns are, and what stands there with none.
use super::*;

const FRACTURED_EDGE: Rgba = ca(0xa29162, 0.5);
const DESECRATED_EDGE: Rgba = ca(0x9fd36a, 0.5);

/// Words on hover for a cell without its own.
pub(super) fn told(id: &'static str, words: impl Into<SharedString>, cell: AnyElement) -> AnyElement {
    let words: SharedString = words.into();
    div().placed(id).relative().tooltip(tip(words)).child(cell).children(crate::flash::mark(if id == "head-listed" { "seller-hover" } else { "" })).into_any_element()
}
pub(super) fn coin(currency: &str) -> Option<(&'static str, &'static str)> {
    match currency {
        "chaos" => Some(("chaos.png", "c")),
        "divine" => Some(("divine.png", "div")),
        "exalted" => Some(("exa.png", "ex")),
        _ => None,
    }
}

impl Panel {
    pub(super) fn small(&self, id: &'static str, on: bool) -> gpui::Stateful<gpui::Div> {
        div().placed(id).flex().flex_none().items_center().h(look::tall(19.)).px(px(6.)).border_1().rounded(px(3.)).label(XS).cursor_pointer()
            .border_color(if on { GOLD } else { CHIP_LINE }).text_color(if on { GOLD_HI } else { DIM }).hover(|s| s.text_color(FG))
    }
    pub(crate) fn icon(text: &'static str, size: f32) -> gpui::Div {
        div().font_family(ICONS).font_weight(FontWeight(900.)).text_size(px(size)).child(text)
    }
    pub(crate) fn trade_button(&self, cx: &mut Context<Self>) -> AnyElement {
        let (inside, outside) = (cx.weak_entity(), cx.weak_entity());
        let links = trade_links(24., self.web.builtin, move |cx| { let _ = inside.update(cx, |this, cx| if let Some(url) = this.clicked_link() { this.open_link(&url, cx) }); },
            move |cx| { let _ = outside.update(cx, |this, cx| if let Some(url) = this.clicked_link() { woke_ui::open_link(&url, cx) }); });
        div().flex().flex_none().child(links).children(self.save_button(24., cx)).into_any_element()
    }
    pub(super) fn bar(&self, l: &Listings, cx: &mut Context<Self>) -> AnyElement {
        let v = &l.table.view;
        let shown = v.listings.len() as f64;
        let plus = |r: &woke_net::trade::listing::SearchResult| if r.inexact { "+" } else { "" };
        let count = div().placed("count").tooltip(tip(words::count(v.result.as_ref().map(|r| (r.total, r.inexact)), v.listings.len(), v.no_answer))).flex().items_baseline().gap(px(3.)).flex_none().min_w(px(56.)).num(px(12.)).map(|d| match &v.result {
            None => d.text_color(FAINT).child("…"),
            Some(r) if r.total > shown => d.child(div().font_weight(FontWeight::SEMIBOLD).child(format!("{shown}")))
                .child(div().text_size(XS).text_color(FAINT).child(format!("/ {}{}", r.total, plus(r)))),
            Some(r) => d.child(div().font_weight(FontWeight::SEMIBOLD).child(format!("{}{}", r.total, plus(r)))),
        });
        let count = count.children(woke_ui::places::word(|| v.result.as_ref().map_or("…".into(), |r| format!("{shown} of {}{} found", r.total, plus(r)))));
        let bar = div().flex().items_center().gap(px(5.)).h(look::tall(24.)).mb(px(8.)).label(SM).whitespace_nowrap().child(count);
        // Until the answer: the dots alone.
        if v.result.is_none() && !l.by_coin { return bar.into_any_element() }
        let (who, narrow) = self.who(false);
        let bar = bar.child(div().placed("who").debug_selector(|| "who".into()).relative().child(crate::online::keeps_spot(&self.who_at)).flex().items_center().gap(px(4.)).min_w_0().px(px(4.)).cursor_pointer().text_color(if narrow { WARN } else { DIM }).hover(|s| s.text_color(FG))
                .child(Self::icon("\u{f1da}", 10.)).children(woke_ui::places::word(|| who.to_string())).child(div().truncate().child(who))
                .on_hover(cx.listener(|this, on: &bool, _, cx| this.hover_who(*on, false, this.who_at.get(), cx)))
                .on_mouse_down(gpui::MouseButton::Left, cx.listener(|this, _, _, cx| this.open_online(this.who_at.get(), false, cx))));
        let poe2 = self.data.is_poe2();
        let (coins, mixed) = self.coins();
        bar.child(self.small("bulk-only", l.bulk).tooltip(tip(words::bulk(l.bulk, v.more_pages, if l.bulk { l.least } else { self.kit.maps.bulk_least() }))).child("Bulk").children(l.said(Spot::Bulk))
                .on_scroll(cx.listener(|this, e: &gpui::ScrollEvent, _, cx| this.wheel_bulk(e, cx)))
                .on_click(cx.listener(|this, _, _, cx| this.toggle_bulk(cx))))
            .map(|d| {
                let pictures: Vec<&str> = ["chaos", "divine", "exalted"].into_iter().filter(|c| match coins.tag() { Some(t) => t == *c, None => currency::steps(poe2, mixed).iter().any(|s| s.tag() == Some(c)) }).collect();
                d.child(self.small("coins", coins != Coins::All).debug_selector(|| "coins".into()).px(px(3.)).tooltip(tip(currency::title(coins, mixed, poe2)))
                    .child(div().flex().justify_center().w(px(if poe2 { 29. } else { 21. })).children(pictures.into_iter().enumerate().filter_map(|(i, c)| {
                        Some(div().when(i > 0, |d| d.ml(px(-5.))).child(picture(coin(c)?.0, 13.)))
                    })))
                    .on_click(cx.listener(|this, _, _, cx| this.step_coins(cx))))
            })
            .when(self.item.category == Some(ItemCategory::CapturedBeast), |d| d.child(self.small("keep-only", l.keep).gap(px(4.))
                .tooltip(tip("Only loaded listings with a chance not to be consumed at the Blood Altar. The trade site can't search for it."))
                .child(Self::icon("\u{f1b8}", 9.)).child("Keep Only").on_click(cx.listener(|this, _, _, cx| this.toggle_keep(cx)))))
            .when_some(self.floor(), |d, from| d.child(self.small("pricier", false).tooltip(tip(words::pricier(&from))).child("Pricier").children(l.said(Spot::Pricier))
                .on_click(cx.listener(|this, _, _, cx| this.pricier(cx)))))
            // Said after the last one was found: the button is gone by then.
            .when(self.floor().is_none(), |d| d.children(l.said(Spot::Pricier).map(|n| n.num(XS).text_color(DIM))))
            .when_some(self.map_exchange(), |d, map| d.child(self.small("exchange-now", false).tooltip(tip(Self::exchange_help(&map))).child("Exchange")
                .on_click(cx.listener(|this, _, _, cx| { let map = this.map_exchange(); this.open_bulk(map, cx) }))))
            .child(div().flex_1())
            .child(div().placed("again").h(look::tall(20.)).min_w(px(20.)).flex().items_center().justify_center().text_color(DIM).cursor_pointer().hover(|s| s.text_color(FG))
                .tooltip(tip("Search again: results are otherwise kept for 5 minutes")).child(Self::icon("\u{f2f1}", 11.)).children(l.said(Spot::Again).map(|n| n.num(XS)))
                .on_click(cx.listener(|this, _, _, cx| this.refresh(cx))))
            .child(self.trade_button(cx))
            .into_any_element()
    }
    /// The table's width, in columns of the usual text size: with bigger text fewer fit.
    pub(super) fn room(&self) -> f32 { self.frame.inner() / look::widened() }
    /// Whether the quality column has its whole heading, with the seller's name still at its widest: under "+3" the name has room already.
    pub(super) fn says_quality(&self, t: &Table) -> bool { self.shows_quality() && !t.no_quality && self.used_least(t) + QUALITY - NUMBER + if t.columns.len() > t.fit { NAME - MORE } else { NAME } <= self.room() + Self::gives(t) }
    /// The width of every column, the time's at its least.
    pub(super) fn used(&self, t: &Table) -> f32 { self.used_least(t) + if self.says_quality(t) { QUALITY - NUMBER } else { 0. } }
    pub(super) fn used_least(&self, t: &Table) -> f32 {
        let numbers = [self.item.stack_size.is_some(), self.shows_level(), self.is_gem(), self.shows_quality() && !t.no_quality, self.six_sockets() && !t.no_sockets].into_iter().filter(|on| *on).count();
        Self::price_width(t) + Self::count_width(t) + NUMBER * numbers as f32 + Self::runes_width(t) + t.columns[..t.fit].iter().map(stat_width).sum::<f32>()
            + if t.columns.len() > t.fit { MORE } else { 0. } + 56. + if self.seller == Seller::No { 0. } else { SELLER }
    }
    pub(super) fn price_width(t: &Table) -> f32 {
        t.snug.map_or(98. + if t.any_yours { 79. } else { 0. }, |s| s.price)
    }
    /// What the price can spare: at the usual text size only your own coin's price has room to.
    pub(super) fn price_gives(t: &Table) -> f32 { if t.snug.is_none() && (t.any_yours || look::widened() > 1.) { 28. } else { 0. } }
    /// What all of them can spare on a table that is too wide.
    pub(super) fn gives(t: &Table) -> f32 { Self::price_gives(t) + Self::count_gives(t) + t.columns[..t.fit].iter().map(stat_gives).sum::<f32>() }
    /// For the name of a seller pointed at: what the table can do without, on every line alike.
    pub(super) fn name_room(&self, t: &Table) -> f32 { (self.room() - self.used(t) + Self::gives(t)).clamp(0., NAME) }
    /// What the tags can.
    pub(super) fn count_gives(t: &Table) -> f32 { if t.tags && t.snug.is_none() { (Self::count_width(t) - t.marks - if t.keeps > 0 { KEEP } else { 0. } - t.tags_need).clamp(0., 28.) } else { 0. } }
    /// The sockets are pictures, which don't grow with the text; the heading does.
    pub(super) fn runes_width(t: &Table) -> f32 {
        let all = 16. + 18. * t.runes as f32;
        if t.runes == 0 { 0. } else if t.snug.is_some() { (all / look::widened()).max(46.) } else { all }
    }
    pub(super) fn count_width(t: &Table) -> f32 { t.snug.map_or(21. + t.ways.width(t.counts) + if t.tags { 62. } else { 0. }, |s| s.count) + if t.snug.is_none() { t.tags_more } else { 0. } + if t.keeps > 0 { KEEP } else { 0. } + t.marks }
    /// The table's other columns, in order: a cell of each for one line. `fade` leaves the last
    /// one out: a time says how old it is in its full colour.
    pub(super) fn cells(&self, t: &Table, fade: f32, first: AnyElement, second: AnyElement, number: impl Fn(&str) -> AnyElement, stats: Vec<AnyElement>, last: AnyElement) -> gpui::Div {
        let (price, count) = (Self::price_width(t), Self::count_width(t));
        let slot = |w: f32, e: AnyElement| div().flex_none().opacity(fade).w(look::wide(w)).h_full().flex().items_center().child(e);
        // Short of room, the two widest and the numbers give some, on every line alike, so the time stays in.
        let give = |w: f32, less: f32, e: AnyElement| slot(w, e).flex_shrink(177. / w).min_w(look::wide(w - less));
        let mut d = div().flex().items_center().w_full().h(look::tall(24.))
            .child(give(price, Self::price_gives(t), first)).child(give(count, Self::count_gives(t), second).debug_selector(|| "tag-cell".into()));
        for (on, what) in [(self.item.stack_size.is_some(), "stack"), (self.shows_level(), "level"), (self.is_gem(), "gem"), (self.shows_quality() && !t.no_quality, "quality"), (self.six_sockets() && !t.no_sockets, "sockets")] {
            if on { d = d.child(give(if what == "quality" && self.says_quality(t) { QUALITY } else { NUMBER }, if self.seller == Seller::No || what == "sockets" { 0. } else { 10. }, number(what))) }
        }
        if t.runes > 0 { d = d.child(slot(Self::runes_width(t), number("runes"))) }
        d.children(stats.into_iter().zip(&t.columns[..t.fit]).map(|(s, c)| give(stat_width(c), stat_gives(c), s))).when(t.columns.len() > t.fit, |d| d.child(div().flex_none().w(look::wide(MORE))))
            .child(div().debug_selector(|| "last-cell".into()).flex_1().min_w(look::wide(if self.seller == Seller::No { 54. + self.name_room(t) } else { 54. + SELLER_LEAST })).h_full().flex().items_center().justify_end().child(last))
    }
    pub(super) fn head(&self, t: &Table) -> AnyElement {
        let word = |s: &str| div().relative().num(XS).font_weight(FontWeight::MEDIUM).text_color(FAINT).whitespace_nowrap().children(woke_ui::places::word(|| s)).child(s.to_uppercase()).into_any_element();
        let right = |s: AnyElement| div().w_full().flex().justify_end().px(px(4.)).child(s).into_any_element();
        let stats = t.columns[..t.fit].iter().enumerate().map(|(i, c)| {
            div().placed(("head", i)).w_full().flex().justify_end().px(px(4.)).tooltip(tip(c.title.clone())).child(word(&c.label)).children(self.range_here(c).map(|r| here_chip(r.clone()).placed(("here", i)).tooltip(tip(format!("Filtered here: {r}"))))).into_any_element()
        }).collect();
        let hidden = t.columns.len() - t.fit;
        let names = self.seller != Seller::No;
        // Left of the last column.
        let more = (hidden > 0).then(|| {
            let titles = t.columns[t.fit..].iter().map(|c| c.title.as_str()).collect::<Vec<_>>().join("\n");
            div().placed("more-stats").absolute().top_0().bottom_0().items_center().map(|d| if names { d.right(relative(1.)) } else { d.right(look::wide(58.)) }).num(XS).text_color(ACCENT).tooltip(tip(titles)).flex().child(format!("+{hidden}"))
                .children(t.columns[t.fit..].iter().enumerate().filter_map(|(i, c)| self.range_here(c).map(|r| here_chip(format!("{} {r}", c.label)).placed(("here-more", i)).tooltip(tip(format!("{}: filtered here, {r}", c.title))))))
        });
        let (inside, outside) = if names { (more, None) } else { (None, more) };
        div().relative().bg(PANEL_2).child(self.cells(t, 1., right(word("Price")), div().into_any_element(), |w| match w {
            "runes" => told("head-runes", "Augment sockets, with the rune or soul core in each. A hollow ring is an empty socket.", right(word("Runes"))),
            // Longer than its column: it starts over the empty end of the one before.
            "sockets" => div().w_full().flex().justify_end().child(div().flex_none().child(told("head-sockets", "Sockets. Gold: all six linked. Blue: six sockets, not all linked.", right(word("Sockets"))))).into_any_element(),
            _ => right(word(match w { "stack" => "Stock", "level" => "iLvl", "gem" => "Level", _ if self.says_quality(t) => "Quality", _ => "Q" })),
        }, stats, div().when(names, |d| d.relative().w_full().h_full().flex().items_center().justify_between().children(inside).child(div().pl(px(8.)).child(word("Seller")))).child(told("head-listed", "One row for each seller: their cheapest. A row with a count opens to that seller's other listings.", div().px(px(8.)).child(word("Listed")).into_any_element())).into_any_element()).h(look::tall(21.)).border_b_1().border_color(LINE_STRONG))
            .children(outside).children(self.mark_spot(woke_price::frame::Stop::Listings)).into_any_element()
    }
    pub(super) fn dots(dots: &[SocketDot]) -> AnyElement {
        div().flex().items_center().px(px(6.)).children(dots.iter().enumerate().map(|(i, d)| div().size(px(7.)).rounded_full()
            .ml(px(if i == 0 { 0. } else if d.link { 2. } else { 5. }))
            .bg(match d.colour.as_str() { "r" => c(0xc8413a), "g" => c(0x6cb33f), "b" => c(0x4f7fd8), "w" => c(0xe8e4da), _ => DIM }))).into_any_element()
    }
    pub(super) fn own(&self, t: &Table) -> AnyElement {
        let num = |s: String| div().w_full().flex().justify_end().px(px(4.)).num(MD).font_weight(FontWeight::SEMIBOLD).child(s).into_any_element();
        let stats = t.columns[..t.fit].iter().enumerate().map(|(i, c)| match c.yours {
            Some(v) => num(woke_net::client::number_text(v)),
            None => div().placed(("own-none", i)).w_full().flex().justify_end().px(px(4.)).num(MD).text_color(DIM).child("–").tooltip(tip("Your item hasn't got this mod")).into_any_element(),
        }).collect();
        let linked = self.item.sockets.as_ref().and_then(|s| s.linked).filter(|n| *n > 0);
        self.cells(t, 1., div().px(px(8.)).num(SM).font_weight(FontWeight::SEMIBOLD).text_color(ACCENT).child("Yours").into_any_element(), div().into_any_element(), |w| match w {
            "level" => num(self.item.item_level.map(|n| n.to_string()).unwrap_or_default()),
            "sockets" if self.preset().filters.socket_colours.is_some() => told("own-sockets", format!("Your sockets: {}", linked.map(|n| format!("{n}L")).unwrap_or_default()), Self::dots(&own_socket_dots(self.item.sockets.as_ref().map_or("", |s| s.layout.as_str())))),
            "sockets" => div().px(px(8.)).num(MD).font_weight(FontWeight::BOLD).text_color(if linked == Some(6) { GOLD_HI } else { DIM }).child(linked.map(|n| format!("{n}L")).unwrap_or_default()).into_any_element(),
            "runes" => told("own-runes", format!("Your item: {} augment sockets", self.item.rune_sockets.unwrap_or(0)), div().px(px(8.)).num(MD).font_weight(FontWeight::BOLD).text_color(DIM).child(self.item.rune_sockets.filter(|n| *n > 0).map(|n| format!("{n}S")).unwrap_or_default()).into_any_element()),
            _ => div().into_any_element(),
        }, stats, div().into_any_element()).placed("own").tooltip(tip("Orange: their number is higher than yours. Blue: lower. The further from yours, the stronger the colour.")).bg(ACCENT_SOFT).border_b_1().border_color(LINE_SOFT).into_any_element()
    }
    /// Under the item's tooltip.
    pub(super) fn sold_by(&self, t: &Table, line: &Line) -> String {
        let of = &t.listings[line.row.members[0]];
        let mut words = if of.listing.is_mine { "Your Own Listing".to_owned() } else { format!("Sold by {}", of.listing.account_name.split('#').next().unwrap_or("")) };
        if let Some((_, n)) = line.seller { words += &format!(", with {n} listings here") }
        if let Some(open) = line.fold { words += if open { ". Click to fold" } else { ". Click for all" } }
        // What the verdict makes of a row, where the item itself has less to say.
        if !crate::item_tip::has_item_tip(&self.data, &of.listing.listed_item) && let Some(more) = line.row.title(of) { words = format!("{words}\n{more}") }
        words
    }
    /// `t`: the table it is in, now or before.
    pub(super) fn listing_line(&self, l: &Listings, t: &Table, i: usize, cx: &mut Context<Self>) -> AnyElement {
        let over = l.over.filter(|_| std::ptr::eq(t, &l.table));
        let line = &t.lines[i];
        let x = &t.listings[line.row.members[0]].listing;
        let chip = |s: &'static str, w: f32| div().flex_none().when(w > 0., |d| d.w(look::wide(w)).flex().justify_center()).px(px(4.)).border_1().border_color(DOWN).rounded(px(2.)).num(px(9.5)).line_height(px(14.)).font_weight(FontWeight::SEMIBOLD).text_color(DOWN).whitespace_nowrap().child(s.to_uppercase());
        // One chip with the line between its halves: each has its own colour and edge.
        let split = |(left, right): (&'static str, &'static str)| div().flex().flex_none()
            .child(chip(left, 0.).rounded_r(px(0.)).border_r_0().text_color(MOD_FRACTURED).border_color(FRACTURED_EDGE))
            .child(chip(right, 0.).rounded_l(px(0.)).text_color(MOD_DESECRATED).border_color(DESECRATED_EDGE));
        let found = coin(&x.price_currency);
        let amount = woke_net::client::number_text(x.price_amount);
        let (amount_wide, yours_wide) = t.snug.map_or((36., 75.), |s| (s.amount, s.yours));
        let price = div().relative().w_full().flex().items_center().justify_end().gap(px(3.)).px(px(8.)).num(MD).whitespace_nowrap()
            .children(woke_ui::places::word(|| format!("asks {} {}", woke_net::client::number_text(x.price_amount), x.price_currency)))
            .child(div().min_w(look::wide(amount_wide)).flex().justify_end().font_weight(FontWeight::MEDIUM).when(line.in_range, |d| d.text_color(ACCENT))
                .when(currency::strikes_ask(&x.price_currency, self.data.is_poe2()), |d| d.line_through()).child(amount))
            .map(|d| match found {
                Some((file, word)) => d.child(picture(file, 16.)).child(div().min_w(px(18.)).label(SM).text_color(DIM).child(word)),
                None => d.child(div().num(SM).text_color(DIM).child(x.price_currency.clone())),
            })
            .when(t.any_yours, |d| d.child(div().w(look::wide(yours_wide)).num(SM).text_color(DIM).opacity(0.8).children(line.yours.clone())));
        let covered = t.ways.covers_tags(&line.way, over == Some(i));
        let second = div().flex().items_center().gap(px(5.)).px(px(8.)).when(!line.marks.is_empty(), |d| d.w_full().overflow_hidden())
            .child(self.way(i, &line.way, x.has_note, t.ways, over == Some(i), t.counts.then_some(line.row.count), cx))
            .children(t.tag(line.row.dropped, x).map(|(what, s)| if what == Tag::Both { split(s.split_once(' ').unwrap_or((s, ""))) } else { chip(s, t.even(what)) }.debug_selector(|| format!("tag-{i}")).map(|d| match what {
                Tag::Sanctified => d.text_color(c(0xf2dc96)).border_color(ca(0xf2dc96, 0.45)),
                Tag::Fractured => d.text_color(MOD_FRACTURED).border_color(FRACTURED_EDGE),
                Tag::Desecrated => d.text_color(MOD_DESECRATED).border_color(DESECRATED_EDGE),
                Tag::LeftOut | Tag::Corrupted | Tag::Both => d,
            }).when(covered, |d| d.invisible())))
            .children(beast_keep(self.item.category.as_ref(), &x.listed_item).map(|n| div().placed(("keep", i)).flex_none().px(px(4.)).border_1().border_color(UP).rounded(px(2.)).num(px(9.5)).line_height(px(14.)).font_weight(FontWeight::SEMIBOLD).text_color(UP).whitespace_nowrap()
                .tooltip(tip(format!("{n}% chance not to be consumed when sacrificed at the Blood Altar"))).child(format!("{n}% keep"))))
            .children(line.marks.iter().take(3).enumerate().map(|(k, (label, r))| rating_box(div().placed(("mark", i * 4 + k)), *r).num(XS).line_height(px(14.)).px(px(4.)).flex_shrink(1.).min_w_0().max_w(look::wide(220.)).truncate()
                .tooltip(tip(format!("{}: {label}", r.word()))).child(label.clone())))
            .when(line.marks.len() > 3, |d| d.child(div().placed(("more-marks", i)).flex_none().text_size(XS).text_color(DIM)
                .tooltip(tip(line.marks[3..].iter().map(|(label, r)| format!("{}: {label}", r.word())).collect::<Vec<_>>().join("\n"))).child(format!("+{}", line.marks.len() - 3))));
        let stats = line.cells.iter().map(|cell| {
            let colour = cell.tone.map_or(FG, |t| mix(if t.higher { HIGHER } else { LOWER }, woke_ui::look::CHECK_FG, 0.3 + 0.7 * t.strength as f32));
            div().w_full().flex().items_center().justify_end().gap(px(2.)).px(px(4.)).num(MD).text_color(colour).whitespace_nowrap()
                .children(cell.tone.map(|t| div().text_size(px(8.)).child(if t.higher { "▲" } else { "▼" }))).child(cell.text.clone()).into_any_element()
        }).collect();
        let right = |s: Option<String>| div().w_full().flex().justify_end().px(px(8.)).num(MD).children(s).into_any_element();
        let age = match line.row.tone { Some(AgeTone::New) => UP, Some(AgeTone::Week) => WARN, Some(AgeTone::Old) => DOWN, _ => DIM };
        // Most are online: only the others have a dot.
        let status = match line.row.status { AccountStatus::Online => None, AccountStatus::Afk => Some(c(0xfb923c)), _ => Some(c(0xf87171)) };
        let lit = l.lit().is_some_and(|s| s == x.account_name);
        // Pointed at, the time makes way for whose it is, on each of their lines. A long name is cut to the
        // cell's room: nothing moves, nothing is covered, and the tooltip has it whole.
        let who = x.account_name.split('#').next().unwrap_or("");
        let said = (lit && self.seller == Seller::No).then(|| div().debug_selector(|| format!("seller-{i}")).min_w_0().truncate().text_color(line.seller.map_or(LOWER, |s| s.0)).child(who.to_string()));
        // Short of room, the name has the cell to itself, and the free space before it.
        let tight = said.is_some() && self.name_room(t) < NAME;
        let time = if line.row.age_text.is_empty() { x.relative_date.clone() } else { line.row.age_text.clone() };
        let last = div().placed(("listed", i)).debug_selector(|| format!("listed-{i}")).h_full().flex().map(|d| if said.is_some() { d.min_w_0() } else { d.flex_none() }).items_center().gap(px(5.)).px(px(8.)).num(SM).text_color(age).whitespace_nowrap()
            .when(tight, |d| d.pl(px(2.)).when(t.columns.len() > t.fit, |d| d.ml(-look::wide(MORE))))
            .when(x.is_mine && self.seller == Seller::No, |d| d.child(div().px(px(4.)).bg(ACCENT_SOFT).text_color(ACCENT).text_size(XS).child("You")))
            .children(status.filter(|_| !tight).map(|s| div().debug_selector(|| format!("away-{i}")).flex_none().size(px(6.)).rounded_full().bg(s)))
            .children(line.seller.filter(|_| !tight).map(|(tone, n)| div().placed(("seller-n", i)).relative().children(woke_ui::places::word(|| format!("×{n}"))).flex_none().flex().items_center().gap(px(3.)).text_color(tone)
                .children(line.fold.map(|open| woke_ui::theme::icon(if open { '\u{f0d7}' } else { '\u{f0da}' }, px(10.)))).when(line.fold.is_some(), |d| d.child(format!("×{n}")))))
            .child(match said { Some(name) => name.into_any_element(), None => time.into_any_element() });
        // Settings: a name on every line. Your own says "You".
        let last = match self.seller {
            Seller::No => last.into_any_element(),
            by => div().w_full().h_full().flex().items_center().child(div().flex_1().min_w_0().pl(px(8.)).num(SM).truncate().map(|d| if x.is_mine {
                d.text_color(ACCENT).child("You")
            } else { d.text_color(DIM).child(if by == Seller::Character { x.ign.clone() } else { x.account_name.clone() }) })).child(last.flex_none()).into_any_element(),
        };
        let fade = if line.row.dropped.is_some() { 0.4 } else if t.view.then.is_some() { 0.6 } else { 1. };
        let stale = if fade < 1. || line.row.band != AgeBand::Stale || t.all_stale { 1. } else if over == Some(i) { 0.85 } else { 0.5 };
        self.cells(t, stale, price.into_any_element(), second.into_any_element(), |w| match w {
            "stack" => right(x.stack_size.map(woke_net::client::number_text)),
            "level" => right(x.item_level.clone()),
            "gem" => {
                let (own, by) = x.level.as_deref().map(|l| woke_net::trade::listing::level_parts(l, x.corrupt_level)).unwrap_or_default();
                let said = x.level.as_deref().zip(by.as_ref()).map(|(level, by)| format!("Level {level}: {own} from the gem, {by} from corruption"));
                div().px(px(8.)).num(MD).flex().gap(px(3.)).child(own)
                    .children(by.zip(said).map(|(by, said)| div().placed(("corrupt-level", i)).text_color(DOWN).child(by).tooltip(tip(said)))).into_any_element()
            }
            "quality" => div().w_full().flex().justify_end().px(px(8.)).num(MD).text_color(c(0x60a5fa)).children(x.quality.clone()).into_any_element(),
            "sockets" if !line.dots.is_empty() => div().placed(("sockets", i)).tooltip(tip(socket_summary(&x.listed_item))).child(Self::dots(&line.dots)).into_any_element(),
            "sockets" => {
                let s = socket_summary(&x.listed_item);
                div().px(px(8.)).num(MD).font_weight(FontWeight::BOLD).text_color(match s.as_str() { "6L" => GOLD_HI, "6S" => c(0x7fa8f0), _ => DIM }).placed(("sockets", i)).tooltip(tip(s.clone())).child(s).into_any_element()
            }
            _ => div().flex().items_center().gap(px(2.)).px(px(8.)).children(line.runes.iter().enumerate().map(|(k, r)| div().placed(("rune", i * 8 + k)).tooltip(tip(r.name.clone().unwrap_or("Empty socket".into()))).child(match &r.icon {
                Some(icon) => item_picture(icon, 16.),
                None => div().size(px(9.)).mx(px(3.)).rounded_full().border_1().border_color(DIM).when(r.name.is_some(), |d| d.bg(DIM)).into_any_element(),
            }))).into_any_element(),
        }, stats, last.into_any_element())
            .placed(("listing", i)).debug_selector(|| format!("listing-{i}")).children(woke_ui::places::word(|| x.account_name.clone())).relative().border_b_1().border_color(LINE_SOFT).opacity(fade).hover(|s| s.bg(ACCENT_SOFT).opacity(fade.max(0.85)))
            .when(line.fold.is_some(), |d| d.cursor_pointer().on_click(cx.listener(move |this, _, _, cx| this.toggle_seller(i, cx))))
            // An open seller's rows are one block.
            .when_some(line.seller.filter(|_| line.fold != Some(false)), |d, (tone, _)| d.bg(Rgba { a: 0.06, ..tone }))
            .when(lit && line.seller.is_some(), |d| d.bg(Rgba { a: 0.14, ..line.seller.map_or(LOWER, |s| s.0) }))
            .when(line.in_range, |d| d.child(div().absolute().left_0().top_0().bottom_0().w(px(2.)).bg(ACCENT)))
            .tooltip(crate::item_tip::inspect::with_menu(crate::listing_tip::listing_tip(self.data.clone(), x.listed_item.clone(), self.sold_by(t, line))))
            .children(line.seller.map(|(tone, _)| div().absolute().right_0().top_0().bottom_0().w(px(3.)).bg(tone)))
            .when(woke_net::table::tip::tip_item(&x.listed_item).is_some(), |d| d.on_mouse_down(gpui::MouseButton::Right, cx.listener(move |this, e: &gpui::MouseDownEvent, _, cx| this.open_item_menu(i, e.position, cx))))
            .on_mouse_down(gpui::MouseButton::Middle, cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.copy_whisper(i, cx) }))
            .on_hover(cx.listener(move |this, on: &bool, _, cx| if let Some(l) = this.listings.as_mut() {
                if *on { l.over = Some(i) } else if l.over == Some(i) { l.over = None }
                cx.notify();
            }))
            .into_any_element()
    }
    pub(super) fn notice(&self) -> gpui::Div {
        div().flex().flex_wrap().items_center().gap(px(8.)).px(px(8.)).py(px(6.)).num(SM).bg(Rgba { a: 0.07, ..INFO }).border_t_1().border_dashed().border_color(LINE)
    }
    /// Its words wrap at the window's edge.
    pub(super) fn notice_of(&self, words: impl Into<SharedString>) -> gpui::Div {
        self.notice().child(div().max_w_full().child(words.into()))
    }
    pub(crate) fn item_menu_layer(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        // Under a row's own menu it stands in that one.
        if self.menu.is_some() { return None }
        Some(item_menu::layer(self.item_menu.as_ref()?, Some(&self.frame), self.kit.unit(), self.data.is_poe2(), cx))
    }
    /// Why rows are hidden or old.
    pub(super) fn foot(&self, l: &Listings, cx: &mut Context<Self>) -> Option<gpui::Stateful<gpui::Div>> {
        let (t, wide) = (&l.table, self.matched().is_none());
        let mut out: Vec<(String, Rgba)> = vec![];
        if t.all_stale && wide { out.push((if t.all_shops { "All unsold for over a week" } else { "All over a week old, so they may be gone" }.into(), WARN)) }
        let some = |n: usize, none: &str| if n > 0 { n.to_string() } else { none.into() };
        if l.bulk && wide { out.push((format!("{} {} with {}+", some(t.bulk_sellers, "No"), if t.bulk_sellers == 1 { "seller" } else { "sellers" }, l.least), DIM)) }
        if t.hidden > 0 && wide { out.push((format!("{} hidden by your Valdo Has / Not", t.hidden), DIM)) }
        if let Some(said) = t.left_out.clone().filter(|_| wide) { out.push((said, DIM)) }
        if l.keep && wide && t.loaded > t.keeps { out.push((format!("{} without the keep mod hidden", t.loaded - t.keeps), DIM)) }
        let fewer = (l.bulk && wide && t.fewer > 0).then(|| div().placed("fewer").debug_selector(|| "fewer".into()).text_color(ACCENT).underline().cursor_pointer().child(words::fewer(t.fewer, l.least)).on_click(cx.listener(|this, _, _, cx| this.show_fewer(cx))));
        (!out.is_empty()).then(|| div().placed("foot").pt(px(5.)).flex().flex_wrap().justify_end().gap_x(px(10.)).num(XS).children(out.into_iter().map(|(words, ink)| div().text_color(ink).child(words))).children(fewer))
    }
    /// The listings, and between them those that fold away.
    fn listing_lines(&self, l: &Listings, w: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        fn leaving(p: &Panel, l: &Listings, above: Option<&str>, now: Instant, out: &mut Vec<AnyElement>, cx: &mut Context<Panel>) {
            for x in l.folding.out.iter().filter(|x| x.above.as_deref() == above) {
                let k = 1. - folded(x.since, now);
                if k > 0. {
                    let line = p.listing_line(l, &x.table, x.at, cx);
                    out.push(div().id(SharedString::from(format!("leaves {}", x.id))).debug_selector(|| "listing-leaves".into()).relative().h(look::tall(24.) * k).opacity(k).overflow_hidden().child(line).child(div().absolute().inset_0().occlude()).into_any_element());
                }
                leaving(p, l, Some(&x.id), now, out, cx);
            }
        }
        let now = cx.background_executor().now();
        let runs = |since: Instant| now.saturating_duration_since(since) < FOLDS;
        if l.folding.out.iter().map(|x| x.since).chain(l.folding.back.values().copied()).any(runs) { w.request_animation_frame() }
        let mut out = vec![];
        leaving(self, l, None, now, &mut out, cx);
        for (i, id) in l.table.ids().enumerate() {
            let line = self.tooltip.motion.arrives(id.to_owned().into(), self.listing_line(l, &l.table, i, cx));
            out.push(match l.folding.back.get(id).filter(|s| runs(**s)).map(|s| folded(*s, now)) {
                Some(k) => div().h(look::tall(24.) * k).opacity(k).overflow_hidden().child(line).into_any_element(),
                None => line.into_any_element(),
            });
            leaving(self, l, Some(id), now, &mut out, cx);
        }
        out
    }
    pub(crate) fn results(&self, w: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let l = self.listings.as_ref()?;
        let t = &l.table;
        let v = &t.view;
        let to_site = |d: gpui::Stateful<gpui::Div>, cx: &mut Context<Self>| d.tooltip(tip("Open this search on the trade site")).child("Browser").on_click(cx.listener(|this, _, _, cx| if let Some(url) = this.trade_link() { this.open_link(&url, cx) }));
        let link = |cx: &mut Context<Self>| to_site(self.small("browser", false), cx);
        let why = |limited: bool, cx: &mut Context<Self>| if limited { crate::allowance::why(&self.frame.meter, self.frame.client.as_ref(), cx) } else { None };
        if let Some(e) = &v.error {
            let failed = div().p(px(12.)).border_1().border_color(BAD_LINE).bg(WELL).num(SM).flex().flex_col().gap(px(8.))
                .relative().children(woke_ui::places::word(|| format!("failed {}", words::failure(e)))).child(div().label(LG).text_color(BAD_FG).child(words::FAILED)).child(words::failure(e))
                .children(why(wait_named(e).is_some(), cx))
                .child(div().flex().gap(px(6.)).child(woke_ui::widgets::bevel("retry").child("Retry").on_click(cx.listener(|this, _, _, cx| this.search(false, false, cx)))).child(to_site(woke_ui::widgets::bevel("browser"), cx)));
            // Another currency can be picked there.
            return Some(div().mt(px(8.)).children(l.by_coin.then(|| self.bar(l, cx))).child(failed).into_any_element());
        }
        let loading = v.fetching && t.lines.is_empty();
        let settled = !v.fetching && v.result.is_some() && v.then.is_none();
        let trade = &self.preset().filters.trade;
        let merchant = trade.merchant_only && !trade.offline;
        let old = self.is_old();
        let then = l.then();
        let total = v.result.as_ref().map(|r| r.total);
        let coins = Coins::of(l.query.currency.as_deref());
        let whites = total.filter(|t| settled && !old && coins == Coins::All && *t < FEW_WHITES && self.preset().filters.rarity.as_ref().is_some_and(|r| !r.disabled && r.value == "normal"));
        let short = self.matched().filter(|m| settled && m.0 < SHORT_LIST);
        let everyone = |cx: &mut Context<Self>| div().placed("everyone").text_color(ACCENT).underline().cursor_pointer().tooltip(tip("Turn Merchant only off and search again: every online seller, in person too.")).child("Search every online seller").on_click(cx.listener(|this, _, _, cx| this.everyone(cx)));
        let wait = l.wait.map(|(from, all)| {
            let left = all.saturating_sub(from.elapsed());
            div().placed("trade-wait").tooltip(tip(words::WAIT)).mb(px(8.)).px(px(8.)).py(px(4.)).flex().flex_col().gap(px(3.)).bg(WELL).border_1().border_color(CHIP_LINE).num(SM)
                .child(div().flex().items_center().gap(px(6.)).child(Self::icon("\u{f252}", 10.).text_color(WARN)).child(div().label(SM).text_color(WARN).relative().children(woke_ui::places::spot(|| "trade-wait")).child("Trade site wait"))
                    .child(div().font_weight(FontWeight::SEMIBOLD).child(wait_clock(left.as_secs_f64())))
                    .when(v.limit_old, |d| d.child(div().placed("wait-old").text_size(XS).text_color(FAINT).child("last search")
                        .tooltip(tip("These listings are from your last search of this item. The new search runs when the wait ends.")))).child(div().flex_1()).child(link(cx)))
                .child(div().h(px(3.)).bg(BEVEL).child(div().h_full().bg(WARN).w(gpui::relative((left.as_secs_f32() / all.as_secs_f32().max(1.)).min(1.)))))
                .children(why(true, cx).map(|w| w.text_size(XS).text_color(DIM)))
        });
        let (failed, held) = (l.more_failed().map(str::to_owned), l.more_wait());
        let more = v.result.is_some() && !old && !loading && (l.loading_more || (!v.fetching && (!t.lines.is_empty() || failed.is_some() || t.left_out.is_some()) && (v.more_pages || v.source_capped)));
        let lines = if loading { vec![] } else { self.listing_lines(l, w, cx) };
        Some(div().mt(px(8.)).when(matches!(l.now, Results::Stale), |d| d.opacity(0.45))
            .when(self.item.info.exchangeable == Some(true), |d| d.child(div().mb(px(8.)).num(px(12.)).text_color(DIM).child(words::EXCHANGE)))
            .when(!old, |d| d.child(match then { Some(ts) => self.past_strip(l, ts, cx), None => self.bar(l, cx) })).children(wait).children(v.no_answer.then(|| silent_strip(v.limit_old, cx.listener(|this, _, _, cx| this.try_again(cx)), link(cx))))
            .children(self.unanswered().then(|| l.slow.strip(l.search.stage(), cx.listener(|this, _, _, cx| this.ask_again(cx)))).flatten())
            .children(self.tooltip.motion.runs(v.fetching && then.is_none(), cx)).child(self.head(t)).when(t.fit > 0 || (!t.columns.is_empty() && (self.shows_level() || self.six_sockets() || t.runes > 0)), |d| d.child(self.own(t)))
            .map(|d| if loading {
                d.children((0..WAITING_ROWS).map(|i| div().h(px(24.)).px(px(8.)).flex().items_center().border_b_1().border_color(LINE_SOFT)
                    .child(woke_ui::parts::states::waiting_bar(("waiting", i), px(9.), (30. + ((i + 1) * 17 % 45) as f32) / 100.))))
            } else {
                d.children(lines)
            })
            .when(then.is_some() && total == Some(0.), |d| d.child(self.notice_of("It found no listings then.")))
            .when(settled && !old && total == Some(0.) && whites.is_none(), |d| d.child(self.notice()
                .child(match coins {
                    Coins::All if merchant => "No listings from Merchant sellers.".into(),
                    Coins::All => "No listings.".into(),
                    one => format!("No listings in {}.", one.what()),
                })
                .children(self.lower_first().map(|w| div().placed("lower-first").debug_selector(|| "lower-first".into()).max_w_full().text_color(FG).child(w)))
                .when(merchant, |d| d.child(everyone(cx)))))
            .when_some(whites, |d, n| {
                let base = woke_price::filters::waystone::name_at_tier(&self.item.info.name, self.preset().filters.map_tier);
                d.child(self.notice_of(if n == 0. { format!("No white {base} listed{}.", if merchant { " by Merchant sellers" } else { "" }) } else { format!("Only {n} white {base} listed.") })
                    .child(div().placed("any-rarity").text_color(ACCENT).cursor_pointer().tooltip(tip("Set the rarity chip to Any and search again: magic and rare copies of this base too, which may carry mods."))
                        .child("Search Any Rarity").on_click(cx.listener(|this, _, _, cx| this.any_rarity(cx))))
                    .when(merchant && n == 0., |d| d.child(everyone(cx))))
            })
            .when(settled && t.hidden > 0 && self.matched().is_none() && t.loaded - t.hidden < SHORT_LIST, |d| {
                let fit = t.loaded - t.hidden;
                d.child(self.notice_of(format!("{} of the {} loaded {} no mod you skip{}", if fit > 0 { format!("Only {fit}") } else { "None".into() }, t.loaded,
                    if fit == 1 { "listing has" } else { "listings have" }, if self.floor().is_some() { ". Pricier loads more." } else { "." })))
            })
            .when(l.keep && settled, |d| {
                let all = total.is_some_and(|n| t.loaded as f64 >= n);
                d.child(self.notice_of(format!("Keep only: {} of the {} {} {} it.{}",
                    if t.keeps > 0 { t.keeps.to_string() } else { "none".into() }, t.loaded, if all { "listings the search found" } else { "loaded" }, if t.keeps == 1 { "has" } else { "have" },
                    if self.floor().is_some() { " Pricier loads more." } else { "" })).children(l.said(Spot::Keep).map(|n| n.ml(px(0.)))))
            })
            .when_some(short, |d, (fit, loaded, total)| {
                let all = loaded as f64 >= total;
                d.child(self.notice_of(format!("{} of the {loaded} {} fit{}.", if fit > 0 { format!("Only {fit}") } else { "None".into() },
                    if all { "listings the search found" } else { "loaded" }, if all { ": searching again finds no more" } else { "" }))
                    .when(!all, |d| d.child(div().text_color(ACCENT).child("Search for these filters ↑"))))
            })
            .when(more, |d| d.child(div().flex().justify_center().py(px(6.)).bg(Rgba { a: 0.07, ..INFO }).border_t_1().border_dashed().border_color(LINE).items_center().gap(px(6.)).map(|d| if v.more_pages || l.loading_more {
                let idle = !l.loading_more && held == 0.;
                d.child(self.small("load-more", false).gap(px(4.)).tooltip(tip(words::load_more(held > 0., v.left_to_load))).when(!idle, |d| d.opacity(0.5).cursor_default())
                    .child(if l.loading_more { "Loading" } else if v.page_no_answer { "Try Again" } else { "Load More" }).when(held > 0., |d| d.child(wait_clock(held)))
                    .on_click(cx.listener(|this, _, _, cx| this.load_more(cx))))
            } else if let Some(from) = self.floor() {
                d.child(self.small("load-pricier", false).tooltip(tip(words::pricier(&from))).child("Pricier").children(l.said(Spot::Pricier)).on_click(cx.listener(|this, _, _, cx| this.pricier(cx))))
            } else { d.child(link(cx)) }.children(failed.filter(|_| !l.loading_more).map(|f| div().num(SM).text_color(WARN).child(f))))))
            .when(settled && !t.warnings.is_empty(), |d| d.child(div().pt(px(4.)).px(px(8.)).label(SM).line_height(px(17.)).text_color(DIM)
                .children(t.warnings.iter().map(|w| div().flex().gap(px(4.)).child(div().flex_none().text_color(WARN).child("⚑")).child(div().debug_selector(|| "warning".into()).flex_1().min_w_0().child(w.clone()))))))
            .children(self.foot(l, cx).filter(|_| settled))
            .into_any_element())
    }
}
