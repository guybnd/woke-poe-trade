//! The Labyrinth, PoE 1 only: which one you're in, and the day's layout.
use woke_base::time::utc_date;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lab { Normal, Cruel, Merciless, Uber }
pub const LABS: [Lab; 4] = [Lab::Normal, Lab::Cruel, Lab::Merciless, Lab::Uber];
/// How a lab sits against your level.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fit { /** The highest one you're up to. */ Fits, Below, Above }

impl Lab {
    pub fn id(self) -> &'static str { match self { Lab::Normal => "normal", Lab::Cruel => "cruel", Lab::Merciless => "merciless", Lab::Uber => "uber" } }
    pub fn of(id: &str) -> Option<Lab> { LABS.into_iter().find(|l| l.id() == id) }
    pub fn name(self) -> &'static str { match self { Lab::Normal => "Normal", Lab::Cruel => "Cruel", Lab::Merciless => "Merciless", Lab::Uber => "Uber" } }
    /// Its rooms' area level. The plaza says 33 for all four.
    pub fn level(self) -> i64 { match self { Lab::Normal => 33, Lab::Cruel => 55, Lab::Merciless => 68, Lab::Uber => 75 } }
    /// poelab.com's page of the day's layout.
    fn usual_page(self) -> &'static str {
        match self { Lab::Normal => "https://www.poelab.com/gtgax", Lab::Cruel => "https://www.poelab.com/r8aws", Lab::Merciless => "https://www.poelab.com/riikv", Lab::Uber => "https://www.poelab.com/wfbra" }
    }
    /// The one set in Settings, when that is an address.
    pub fn page(self, set: Option<&str>) -> &str {
        let set = woke_base::text::trim(set.unwrap_or(""));
        let low = set.to_ascii_lowercase();
        if low.starts_with("http://") || low.starts_with("https://") { set } else { self.usual_page() }
    }
    pub fn fit(self, level: Option<i64>) -> Option<Fit> {
        let yours = level.filter(|l| *l > 0)?;
        if self.level() > yours { return Some(Fit::Above) }
        Some(if LABS.into_iter().rfind(|l| l.level() <= yours) == Some(self) { Fit::Fits } else { Fit::Below })
    }
    /// "Area level 68: the lab for your level 70".
    pub fn fit_title(self, level: Option<i64>) -> String {
        let (area, yours) = (self.level(), level.unwrap_or(0));
        match self.fit(level) {
            None => format!("Area level {area}"),
            Some(Fit::Fits) => format!("Area level {area}: the lab for your level {yours}"),
            Some(Fit::Above) => format!("Area level {area}: above your level {yours}"),
            Some(Fit::Below) => format!("Area level {area}: below your level {yours}"),
        }
    }
    pub fn at_level(area: i64) -> Lab { LABS.into_iter().find(|l| area <= l.level()).unwrap_or(Lab::Uber) }
}

/// Aspirants' Plaza, by its id: the same in every language, and for every lab.
pub fn is_plaza(area: &str) -> bool { let l = area.to_ascii_lowercase(); l == "labyrinth_airlock" || l.ends_with("_labyrinth_airlock") }
/// The lab a room is in. The plaza can't tell.
pub fn of_room(area: &str, level: Option<i64>) -> Option<Lab> { level.filter(|_| !is_plaza(area)).map(Lab::at_level) }

/// The layout's own date, when it's from before today's lab: a picture's address has it.
pub fn stale(picture: &str, now: i64) -> Option<&str> {
    let b = picture.as_bytes();
    let date = (0..b.len().saturating_sub(9)).find(|i| b[*i..i + 10].iter().enumerate().all(|(k, c)| if k == 4 || k == 7 { *c == b'-' } else { c.is_ascii_digit() })).map(|i| &picture[i..i + 10])?;
    (date < utc_date(now as f64).as_str()).then_some(date)
}
/// The picture's name says that it is another lab's.
pub fn of_another(picture: &str, lab: Lab) -> bool {
    let name = picture.rsplit('/').next().unwrap_or("").to_ascii_lowercase();
    !name.contains(lab.id()) && LABS.into_iter().any(|l| name.contains(l.id()))
}
/// On poelab's page: the address of the layout's picture (today's FIND_LAYOUT_JS).
pub const FIND_LAYOUT: &str = "(() => { const pick = document.getElementById('notesImg') || Array.from(document.images).find(i => /labfiles/i.test(i.src)); return pick ? pick.src : null })()";
/// Labs change at midnight UTC.
pub fn until_reset(now: i64) -> i64 { 86_400_000 - now.rem_euclid(86_400_000) }
