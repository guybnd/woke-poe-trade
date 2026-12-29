//! The filters that search one version of a gem (gem-versions/versions.ts).

use crate::filters::types::*;
use woke_core::data::BaseType;

/// Everything a click on a version sets.
#[derive(Debug, Clone, PartialEq)]
pub struct VersionFields {
    exact: SearchFilter,
    relaxed: Option<RelaxedSearch>,
    level: Option<FilterNumeric>,
    quality: Option<FilterNumeric>,
    corrupted: Option<CorruptedFilter>,
    imbued: bool,
    vaal: GemVaal,
}

/// This search for the gem's normal form, or for its Vaal one.
pub(crate) fn form(now: &SearchFilter, base: &BaseType, vaal: Option<&BaseType>, is_vaal: bool) -> SearchFilter {
    let named = |b: &BaseType| SearchFilter { base_type: Some(b.name.clone()), base_type_trade: Some(b.name.clone()), ..SearchFilter::default() };
    let mut exact = now.clone();
    let is_named = |vaal: &BaseType| now.base_type.as_deref() == Some(vaal.name.as_str());
    match (is_vaal, vaal, &mut exact.sub) {
        (true, Some(_), Some(sub)) => sub.disabled = false,
        (true, Some(vaal), sub) => if !is_named(vaal) { *sub = Some(Box::new(SubSearch { search: named(vaal), disabled: false })) },
        (false, _, Some(sub)) => sub.disabled = true,
        // The copied gem's own name is its Vaal form: the normal one by name.
        (false, Some(vaal), _) => if is_named(vaal) { exact = named(base) },
        _ => {}
    }
    exact
}

#[derive(Debug, Clone, Copy)]
pub struct Version<'a> {
    pub level: f64,
    pub quality: f64,
    pub corrupted: bool,
    pub is_vaal: bool,
    /// The gem's normal form and its Vaal form.
    pub base: &'a BaseType,
    pub vaal: Option<&'a BaseType>,
}

impl VersionFields {
    pub fn of(f: &ItemFilters) -> VersionFields {
        VersionFields {
            exact: f.search_exact.clone(), relaxed: f.search_relaxed.clone(), level: f.gem_level, quality: f.quality, corrupted: f.corrupted, imbued: f.imbued_gem, vaal: f.gem_vaal,
        }
    }
    pub(crate) fn level(&self) -> Option<FilterNumeric> { self.level }
    pub(crate) fn quality(&self) -> Option<FilterNumeric> { self.quality }
    pub(crate) fn is_form(&self, forms: Option<&(std::sync::Arc<BaseType>, std::sync::Arc<BaseType>)>) -> bool { forms.is_some_and(|(b, v)| form(&self.exact, b, Some(v), true) == self.exact) }
    pub fn put(self, f: &mut ItemFilters) {
        f.gem_vaal = self.vaal;
        (f.search_exact, f.search_relaxed, f.gem_level) = (self.exact, self.relaxed, self.level);
        (f.quality, f.corrupted, f.imbued_gem) = (self.quality, self.corrupted, self.imbued);
    }
    /// At least the version's level and quality, whose cheapest listings are that
    /// version, corrupted or not.
    pub fn searching(f: &ItemFilters, v: &Version) -> VersionFields {
        let at_least = |value: f64, from: f64| FilterNumeric { value, max: None, disabled: value <= from, suggested: false };
        VersionFields {
            exact: form(&f.search_exact, v.base, v.vaal, v.is_vaal), relaxed: None, vaal: GemVaal::default(), level: Some(at_least(v.level, 1.)),
            // Empower, Enlighten and Enhance have no quality box: none is added.
            quality: (f.quality.is_some() || v.quality > 0.).then(|| at_least(v.quality, 0.)),
            corrupted: Some(CorruptedFilter { search: if v.corrupted { CorruptedSearch::Corrupted } else { CorruptedSearch::NotCorrupted }, twice: false }),
            imbued: v.corrupted && v.level >= 20.,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gem(name: &str) -> BaseType { BaseType { name: name.into(), ref_name: name.into(), ..BaseType::default() } }
    fn filters(name: &str) -> ItemFilters {
        let trade = TradeOptions {
            offline: false, online_in_league: false, merchant_only: true, listed: None, currency: None, league: "L".into(), collapse_listings: Collapse::App, collapse_merchant: false,
        };
        let mut f = ItemFilters::new(trade);
        f.search_exact.base_type = Some(name.into());
        f
    }

    #[test]
    fn a_version_sets_level_quality_and_form() {
        let (base, vaal) = (gem("Fireball"), gem("Vaal Fireball"));
        let v = Version { level: 21., quality: 20., corrupted: true, is_vaal: true, base: &base, vaal: Some(&vaal) };
        let mut f = filters("Fireball");
        let own = VersionFields::of(&f);
        let set = VersionFields::searching(&f, &v);
        assert_eq!(set.exact.sub.as_ref().unwrap().search.base_type.as_deref(), Some("Vaal Fireball"));
        assert!(set.imbued);
        set.clone().put(&mut f);
        assert_eq!(VersionFields::of(&f), set);
        // Back to the normal form: the Vaal part goes off.
        let clean = VersionFields::searching(&f, &Version { is_vaal: false, corrupted: false, ..v });
        assert!(clean.exact.sub.as_ref().unwrap().disabled && !clean.imbued);
        own.clone().put(&mut f);
        assert_eq!(VersionFields::of(&f), own);
        // A gem copied as its Vaal form is searched by the normal name.
        let normal = VersionFields::searching(&filters("Vaal Fireball"), &Version { is_vaal: false, quality: 0., ..v });
        assert_eq!(normal.exact.base_type.as_deref(), Some("Fireball"));
        assert_eq!(normal.quality, None);
    }
}
