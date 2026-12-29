//! The sections of the Loot tab: every item belongs to one. In the order
//! their pages come in, so a section's page follows from its place.

use crate::words;

words! {
    pub enum Cat {
        Orbs "orbs",
        Influence "influence",
        Catalysts "catalysts",
        Atlas "atlas",
        Expedition "expedition",
        Tainted "tainted",
        Essences "essences",
        Fossils "fossils",
        Oils "oils",
        Delirium "delirium",
        Omens "omens",
        Tattoos "tattoos",
        Ducats "ducats",
        Threads "threads",
        Splinters "splinters",
        Harvest "harvest",
        Embers "embers",
        Runegrafts "runegrafts",
        Gold "gold",
        Other "other",
        Orbs2 "orbs2",
        Essences2 "essences2",
        Omens2 "omens2",
        Runes2 "runes2",
        Cores2 "cores2",
        Idols2 "idols2",
        Augments2 "augments2",
        Legacy2 "legacy2",
        Catalysts2 "catalysts2",
        Emotions2 "emotions2",
        Splinters2 "splinters2",
        Abyss2 "abyss2",
        Wombgifts2 "wombgifts2",
        Exped2 "exped2",
        Verisium2 "verisium2",
        Forge2 "forge2",
        Alloys2 "alloys2",
        Currother2 "currother2",
        Invites "invites",
        Uber "uber",
        Shaper "shaper",
        Crests "crests",
        Emblems "emblems",
        Lab "lab",
        Fragother "fragother",
        Frag2 "frag2",
        Tablets2 "tablets2",
        Keys2 "keys2",
        Cardcur "cardcur",
        Carduniq "carduniq",
        Cardgem "cardgem",
        Cardgear "cardgear",
        Cardmap "cardmap",
        Cardother "cardother",
        Uniqchase "uniqchase",
        Uniqplain "uniqplain",
        Uniqvar "uniqvar",
        Uniqearly "uniqearly",
        Uniqboss "uniqboss",
        Uniqbossmix "uniqbossmix",
        Uniqfoul "uniqfoul",
        Uniqspec "uniqspec",
        Uniqrep "uniqrep",
        Uniqlinks "uniqlinks",
        Uniqcraft2 "uniqcraft2",
        Uniqtablet2 "uniqtablet2",
        Gemexc "gemexc",
        Gemawk "gemawk",
        Gemtrans "gemtrans",
        Gemvaal "gemvaal",
        Gemsup "gemsup",
        Gemskill "gemskill",
        Gemskill2 "gemskill2",
        Gemspirit2 "gemspirit2",
        Gemsup2 "gemsup2",
        Gemlineage2 "gemlineage2",
        Mapnormal "mapnormal",
        Mapend "mapend",
        Mapguard "mapguard",
        Maporig "maporig",
        Mapmods "mapmods",
        Mapcorr "mapcorr",
        Mapblight "mapblight",
        Mapravaged "mapravaged",
        Mapuniq "mapuniq",
        Jewabyss "jewabyss",
        Jewplain "jewplain",
        Jewclus "jewclus",
        Jewels2 "jewels2",
        Lgexped "lgexped",
        Lgheist "lgheist",
        Lgchron "lgchron",
        Lgviscera "lgviscera",
        Lgkeys "lgkeys",
        Lgult "lgult",
        Lgsanctum "lgsanctum",
        Lgcharts "lgcharts",
        Lgmerc "lgmerc",
        Lgheistgear "lgheistgear",
        Lgcorpse "lgcorpse",
        Lgwomb "lgwomb",
        Relics2 "relics2",
        Logbook2 "logbook2",
        Sgveil "sgveil",
        Sgmods "sgmods",
        Sgvar "sgvar",
        Sginfl "sginfl",
        Sgclass "sgclass",
        Sgshroud "sgshroud",
        Sgidol "sgidol",
        Flasklife "flasklife",
    }
}

words! {
    /// The pages of the Loot tab.
    pub enum Kind {
        Currency "currency",
        Gold "gold",
        Fragments "fragments",
        Cards "cards",
        Uniques "uniques",
        Gems "gems",
        Maps "maps",
        Jewels "jewels",
        League "league",
        Special "special",
        Flasks "flasks",
    }
}

words! {
    /// What a section does without a word from you.
    pub enum Mode {
        Off "off",
        Auto "auto",
        Always "always",
    }
}

impl Cat {
    pub fn kind(self) -> Kind {
        use Cat::*;
        match self {
            Gold => Kind::Gold,
            _ if self <= Currother2 => Kind::Currency,
            _ if self <= Keys2 => Kind::Fragments,
            _ if self <= Cardother => Kind::Cards,
            _ if self <= Uniqtablet2 => Kind::Uniques,
            _ if self <= Gemlineage2 => Kind::Gems,
            _ if self <= Mapuniq => Kind::Maps,
            _ if self <= Jewels2 => Kind::Jewels,
            _ if self <= Logbook2 => Kind::League,
            _ if self <= Sgidol => Kind::Special,
            _ => Kind::Flasks,
        }
    }
    pub fn mode(self) -> Mode {
        use Cat::*;
        let always = matches!(
            self,
            Tablets2 | Uniqboss | Uniqchase | Uniqvar | Uniqrep | Uniqtablet2 | Gemexc | Gemawk | Gemtrans | Gemskill2 | Gemspirit2 | Gemsup2 | Gemlineage2
                | Lgchron | Lgviscera | Lgkeys | Lgult | Lgmerc | Lgexped | Lgcorpse | Relics2 | Logbook2 | Jewabyss | Jewplain | Jewels2 | Mapuniq
        );
        if always || self.kind() == Kind::Special { Mode::Always } else { Mode::Auto }
    }
}

/// The page of a key in the saved settings, which can be a page or a section.
pub fn kind_of_key(key: &str) -> Kind {
    Kind::parse(key).unwrap_or_else(|| Cat::parse(key).map_or(Kind::Currency, Cat::kind))
}
