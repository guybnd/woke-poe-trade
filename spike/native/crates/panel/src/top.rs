//! The check's first lines (Guy's pick D): the name, its switches and its numbers on two
//! lines, as low as they get. Each part is measured first, then put where it fits.
use super::filter_chip::FilterChip;
use gpui::{AnyElement, App, AvailableSpace, Bounds, Element, ElementId, Entity, GlobalElementId, InspectorElementId, IntoElement as _, LayoutId, Pixels, Point, Size, Style, Window, point, px, size};

const GAP: f32 = 5.;
const LINE_GAP: f32 = 6.;
/// Between the numbers in their column and what's left of them.
const BESIDE: f32 = 8.;

pub(crate) struct Top {
    pub width: Pixels,
    pub name: AnyElement,
    /// The base beside a unique's name: whole, or not at all.
    pub base: Option<AnyElement>,
    /// The switches go on beside the name. Else they start the next line.
    pub flows: bool,
    pub switches: Vec<AnyElement>,
    /// At the right end of a line.
    pub facts: Vec<AnyElement>,
    pub filter: Option<Entity<FilterChip>>,
    /// The numbers twice: on one line, and in a column at the right.
    pub flat: Option<AnyElement>,
    pub stack: Option<AnyElement>,
}

type Sizes = Vec<Size<Pixels>>;
/// What stands on one line, by its place in the list of parts.
#[derive(Default, Clone, Debug, PartialEq)]
struct Line { left: Vec<usize>, right: Vec<usize> }

impl Line {
    fn used(&self, sizes: &Sizes) -> Pixels {
        self.left.iter().chain(&self.right).map(|i| sizes[*i].width + px(GAP)).sum()
    }
    fn takes(&self, w: Pixels, sizes: &Sizes, width: Pixels) -> bool {
        self.left.is_empty() && self.right.is_empty() || self.used(sizes) + w <= width
    }
    fn high(&self, sizes: &Sizes) -> Pixels {
        self.left.iter().chain(&self.right).map(|i| sizes[*i].height).fold(px(0.), Pixels::max)
    }
}
fn height(lines: &[Line], sizes: &Sizes) -> Pixels {
    lines.iter().map(|l| l.high(sizes)).sum::<Pixels>() + px(LINE_GAP) * lines.len().saturating_sub(1) as f32
}
/// Part 0 is the name. The left ones wrap; one for the right goes on the lowest line with room for it.
fn arrange(sizes: &Sizes, left: usize, flows: bool, width: Pixels) -> Vec<Line> {
    let mut lines = vec![Line { left: vec![0], right: vec![] }];
    for i in 1..left {
        if i == 1 && !flows || !lines.last().is_some_and(|l| l.takes(sizes[i].width, sizes, width)) { lines.push(Line::default()) }
        if let Some(l) = lines.last_mut() { l.left.push(i) }
    }
    for i in left..sizes.len() { put_right(&mut lines, i, sizes, width, false) }
    lines
}
fn put_right(lines: &mut Vec<Line>, i: usize, sizes: &Sizes, width: Pixels, first: bool) {
    let fits = |l: &Line| l.takes(sizes[i].width, sizes, width);
    let at = if first { lines.iter().position(fits) } else { lines.iter().rposition(fits) };
    match at { Some(at) => lines[at].right.push(i), None => lines.push(Line { left: vec![], right: vec![i] }) }
}

fn natural() -> Size<AvailableSpace> { size(AvailableSpace::MaxContent, AvailableSpace::MaxContent) }
/// No wider than there is room.
fn within(el: &mut AnyElement, width: Pixels, w: &mut Window, cx: &mut App) -> Size<Pixels> {
    let own = el.layout_as_root(natural(), w, cx);
    if own.width <= width { return own }
    el.layout_as_root(size(AvailableSpace::Definite(width), AvailableSpace::MaxContent), w, cx)
}

impl Element for Top {
    /// Each part with where it stands.
    type RequestLayoutState = Vec<(AnyElement, Point<Pixels>)>;
    type PrepaintState = ();
    fn id(&self) -> Option<ElementId> { None }
    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> { None }
    fn request_layout(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, w: &mut Window, cx: &mut App) -> (LayoutId, Self::RequestLayoutState) {
        let full = self.width;
        let mut name = std::mem::replace(&mut self.name, gpui::Empty.into_any_element());
        let whole = name.layout_as_root(natural(), w, cx).width;
        let mut parts = vec![name];
        parts.append(&mut self.switches);
        let left = parts.len();
        parts.append(&mut self.facts);
        let mut sizes: Sizes = vec![Size::default()];
        for p in &mut parts[1..] { sizes.push(within(p, full, w, cx)) }
        let mut stack = self.stack.take();
        let column = stack.as_mut().map(|s| s.layout_as_root(natural(), w, cx)).unwrap_or_default();

        // In a column when the name fits beside it whole and one line of numbers isn't lower.
        let narrow = full - column.width - px(BESIDE);
        let mut flat = self.flat.take();
        let mut one = sizes.clone();
        one[0] = within(&mut parts[0], full, w, cx);
        one.extend(flat.as_mut().map(|f| within(f, full, w, cx)));
        let level = arrange(&one, left, self.flows, full);
        let mut width = full;
        let mut lines = level;
        let mut beside = None;
        if let Some(s) = stack && whole <= narrow {
            sizes[0] = one[0];
            let by = arrange(&sizes, left, self.flows, narrow);
            if height(&by, &sizes).max(column.height) <= height(&lines, &one) + px(2.) { (beside, lines, width) = (Some(s), by, narrow) }
        }
        let numbers = beside.is_none().then_some(flat).flatten();
        let mut sizes = if beside.is_some() { sizes } else { one };
        let last = numbers.is_some().then_some(parts.len());
        parts.extend(numbers);

        if let Some(mut b) = self.base.take() {
            let b_size = b.layout_as_root(natural(), w, cx);
            if lines[0].takes(b_size.width, &sizes, width) {
                lines[0].left.insert(1, parts.len());
                parts.push(b);
                sizes.push(b_size);
            }
        }
        // It comes after the check is drawn: whole where there is room, else just its mark, so nothing moves for it.
        if let Some(chip) = self.filter.take() {
            let made = |short: bool, w: &mut Window, cx: &mut App| {
                chip.update(cx, |c, _| c.short = short);
                let mut el = chip.clone().into_any_element();
                let s = el.layout_as_root(natural(), w, cx);
                (el, s)
            };
            let mut found = made(false, w, cx);
            if found.1.width > px(0.) {
                // The column of numbers can leave a line free under the rest.
                let spare = beside.is_some() && height(&lines, &sizes) + px(LINE_GAP) + found.1.height <= column.height;
                if !spare && !lines.iter().any(|l| l.takes(found.1.width, &sizes, width)) { found = made(true, w, cx) }
                let i = parts.len();
                parts.push(found.0);
                sizes.push(found.1);
                put_right(&mut lines, i, &sizes, width, !self.flows);
                // Before the numbers.
                if let Some(l) = lines.iter_mut().find(|l| l.right.contains(&i)) && let Some(n) = l.right.iter().position(|x| Some(*x) == last) { l.right.pop(); l.right.insert(n, i) }
            }
        }

        let mut at = vec![point(px(0.), px(0.)); parts.len()];
        let mut y = px(0.);
        for l in &lines {
            let high = l.high(&sizes);
            let mut put = |i: usize, x: Pixels| at[i] = point(x, y + (high - sizes[i].height) / 2.);
            let mut x = px(0.);
            for i in &l.left { put(*i, x); x += sizes[*i].width + px(GAP) }
            let mut x = width;
            for i in l.right.iter().rev() { x -= sizes[*i].width; put(*i, x); x -= px(GAP) }
            y += high + px(LINE_GAP);
        }
        let mut high = height(&lines, &sizes);
        // Dropped ones are the parts no line holds.
        let mut placed: Vec<_> = parts.into_iter().zip(at).collect();
        if let Some(s) = beside {
            high = high.max(column.height);
            placed.push((s, point(full - column.width, px(0.))));
        }
        let style = Style { size: size(full.into(), high.into()), flex_shrink: 0., ..Default::default() };
        (w.request_layout(style, None, cx), placed)
    }
    fn prepaint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, b: Bounds<Pixels>, parts: &mut Self::RequestLayoutState, w: &mut Window, cx: &mut App) {
        for (el, at) in parts { el.prepaint_at(b.origin + *at, w, cx); }
    }
    fn paint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, _: Bounds<Pixels>, parts: &mut Self::RequestLayoutState, _: &mut (), w: &mut Window, cx: &mut App) {
        for (el, _) in parts { el.paint(w, cx) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sizes(w: &[f32]) -> Sizes { w.iter().map(|w| size(px(*w), px(24.))).collect() }
    fn says(lines: &[Line]) -> Vec<(Vec<usize>, Vec<usize>)> { lines.iter().map(|l| (l.left.clone(), l.right.clone())).collect() }

    #[test]
    fn the_name_leads_and_the_rest_wraps() {
        // Name, two switches, one for the right.
        let s = sizes(&[150., 80., 90., 60.]);
        assert_eq!(says(&arrange(&s, 3, true, px(426.))), [(vec![0, 1, 2], vec![3])]);
        assert_eq!(says(&arrange(&s, 3, true, px(340.))), [(vec![0, 1, 2], vec![]), (vec![], vec![3])], "never on top of another");
        assert_eq!(says(&arrange(&s, 3, true, px(250.))), [(vec![0, 1], vec![]), (vec![2], vec![3])]);
        assert_eq!(says(&arrange(&s, 3, false, px(426.))), [(vec![0], vec![]), (vec![1, 2], vec![3])], "a name that is no switch keeps its line");
        assert_eq!(height(&arrange(&s, 3, false, px(426.)), &s), px(54.));
    }
    #[test]
    fn one_wider_than_the_window_stands_alone() {
        let s = sizes(&[500., 80.]);
        assert_eq!(says(&arrange(&s, 2, true, px(426.))), [(vec![0], vec![]), (vec![1], vec![])]);
    }
}
