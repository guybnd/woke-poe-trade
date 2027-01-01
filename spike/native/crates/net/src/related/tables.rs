//! Who drops what, and the keystones conquerors give. PoE 1's.

/// Uniques only one boss drops that the drop groups don't list, by poedb or the wiki's item pages (1 Jan 2027).
pub const BOSS_DROPS: [(&str, &[&str]); 30] = [
    ("Aul, the Crystal King", &["Ahkeli's Meadow", "Aul's Uprising", "Crown of the Tyrant", "Putembo's Mountain", "Uzaza's Valley"]),
    ("Kurgal, the Blackblooded", &["Ahkeli's Valley", "Command of the Pit", "Hale Negator", "Putembo's Meadow", "Uzaza's Mountain"]),
    ("Ahuatotli, the Blind", &["Ahkeli's Mountain", "Cerberus Limb", "Doryani's Machinarium", "Putembo's Valley", "Uzaza's Meadow", "Curiosity"]),
    ("Atziri, Queen of the Vaal", &["Atziri's Promise", "Atziri's Step", "Doryani's Invitation", "Pledge of Hands"]),
    ("Uber Atziri", &["Atziri's Acuity", "Atziri's Disfavour", "Atziri's Reflection", "Atziri's Rule", "Atziri's Splendour", "Beauty", "The Vertex", "Triumvirate Authority"]),
    ("Incarnation of Dread", &["Bonemeld", "Seven Teachings", "The Dark Monarch", "Wine of the Prophet"]),
    ("Incarnation of Fear", &["Enmity's Embrace", "Servant of Decay", "Starcaller", "The Unseen Hue"]),
    ("Olroth, Origin of the Fall", &["Cadigan's Crown", "Heroic Tragedy", "Olroth's Resolve", "Vorana's March"]),
    ("Velka, the Tide Witch", &["Pearl of Tsoatha", "Seablister", "Stormblood", "The Crustacean's Call"]),
    ("an Abyss Lich", &["Amanamu's Gaze", "Bubonic Trail", "Darkness Enthroned", "Kurgal's Gaze", "Lightpoacher", "Shroud of the Lightless", "Tombfist", "Ulaman's Gaze", "Tecrod's Gaze"]),
    ("The Trialmaster", &["Ambition", "Yaomac's Accord", "Glimpse of Chaos", "Hateforge", "Ixchel's Temptation", "Mahuxotl's Machination"]),
    ("Sasan, the Bandit Lord", &["The Living Blade", "The Bandit Lord's Band"]),
    ("Admiral Valerius", &["Admiral's Arrogance"]),
    ("Ersi, Mother of Thorns", &["Bear's Girdle"]),
    ("Captainsbane", &["Dread Captain's Cutlass"]),
    ("The Pillars of Arun", &["Gorgon's Gaze"]),
    ("Janaar, the Omen", &["Plume of Pursuit"]),
    ("The Black Knight", &["Svalinn"]),
    ("Namharim, Born of Night", &["The Felbog Fang"]),
    ("Effulgent Blightworm", &["Putrid Seed"]),
    ("Uber Incarnation of Dread", &["The Hallowed Monarch", "Whispers of Infinity", "Wellwater Phylactery", "The Golden Charlatan", "Mantle of Dreams"]),
    ("Craiceann, First of the Deep", &["Craiceann's Carapace", "Craiceann's Chitin", "Craiceann's Pincers", "Craiceann's Tracks"]),
    ("Farrul, First of the Plains", &["Farrul's Bite", "Farrul's Chase", "Farrul's Fur", "Farrul's Pounce"]),
    ("Fenumus, First of the Night", &["Fenumus' Shroud", "Fenumus' Spinnerets", "Fenumus' Toxins", "Fenumus' Weave"]),
    ("Saqawal, First of the Sky", &["Saqawal's Flock", "Saqawal's Nest", "Saqawal's Talons", "Saqawal's Winds"]),
    ("Lycia, Herald of the Scourge", &["The Blood of Innocence", "The Chains of Castigation", "The Original Scripture", "The Power and the Promise", "The Second Sacrament", "The Broken Censer", "The First Crest", "The Gilded Chalice", "The Hour of Divinity", "The Night Lamp", "Unholy Accomplice"]),
    ("Uber Uber Elder", &["Call of the Void", "Curio of Decay", "Impresence", "Soul Ascension", "Sublime Vision", "The Devourer of Minds", "The Eternity Shroud", "Voidforge"]),
    ("Uber Hillock", &["Oni-Goroshi"]),
    ("a Delirium Boss", &["Calamitous Visions", "Kitava's Teachings", "Natural Affinity", "One With Nothing", "The Front Line", "The Interrogation", "The Siege"]),
    ("It That Was Tul and Esh", &["Choir of the Storm", "Esh's Mirror", "Esh's Visage", "Hand of Thought and Motion", "Hand of Wisdom and Action", "Presence of Chayula", "Severed in Sleep", "Skin of the Lords", "Skin of the Loyal", "The Anticipation", "The Blue Dream", "The Blue Nightmare", "The Formless Flame", "The Formless Inferno", "The Green Dream", "The Green Nightmare", "The Halcyon", "The Infinite Pursuit", "The Pandemonius", "The Perfect Form", "The Red Dream", "The Red Nightmare", "The Red Trail", "The Snowblind Grace", "The Surrender", "Tulborn", "Tulfall", "United in Dream", "Uul-Netol's Embrace", "Uul-Netol's Kiss", "Voice of the Storm", "Xoph's Blood", "Xoph's Heart", "Xoph's Inception", "Xoph's Nurture"]),
];

pub struct Conqueror {
    /// As the trade site's id names it: explicit.pseudo_timeless_jewel_<id>.
    pub id: &'static str,
    pub name: &'static str,
    /// Its name and lines.
    pub keystone: Option<(&'static str, &'static [&'static str])>,
}
const fn who(id: &'static str, name: &'static str, keystone: &'static str, lines: &'static [&'static str]) -> Conqueror {
    Conqueror { id, name, keystone: Some((keystone, lines)) }
}

/// Each Timeless jewel's conquerors, in the game's order.
pub const TIMELESS: [(&str, [Conqueror; 3]); 6] = [
    ("Glorious Vanity", [
        who("xibaqua", "Xibaqua", "Divine Flesh", &["All Damage taken bypasses Energy Shield", "50% of Elemental Damage taken as Chaos Damage", "+5% to maximum Chaos Resistance"]),
        who("ahuana", "Ahuana", "Immortal Ambition", &["Energy Shield starts at zero", "Cannot Recharge or Regenerate Energy Shield", "Lose 5% of Energy Shield per second", "Life Leech effects are not removed when Unreserved Life is Filled", "Life Leech effects Recover Energy Shield instead while on Full Life"]),
        who("doryani", "Doryani", "Corrupted Soul", &["50% of Non-Chaos Damage taken bypasses Energy Shield", "Gain 15% of Maximum Life as Extra Maximum Energy Shield"]),
    ]),
    ("Lethal Pride", [
        who("kaom", "Kaom", "Strength of Blood", &["Life Recovery from Non-Instant Leech is not applied", "2% additional Physical Damage Reduction for every 3% Life Recovery per second from Leech"]),
        who("rakiata", "Rakiata", "Tempered by War", &["50% of Cold and Lightning Damage taken as Fire Damage", "50% less Cold Resistance", "50% less Lightning Resistance"]),
        who("akoya", "Akoya", "Chainbreaker", &["Mana Recovery from Regeneration is not applied", "1 Rage Regenerated for every 25 Mana Regeneration per Second", "Does not delay Inherent Loss of Rage", "Skills Cost +3 Rage"]),
    ]),
    ("Brutal Restraint", [
        who("balbala", "Balbala", "The Traitor", &["Flasks Gain 4 Charges per empty Flask Slot every 5 seconds"]),
        who("asenath", "Asenath", "Dance with Death", &["Can't use Helmets", "Your Critical Strike Chance is Lucky", "Your Damage with Critical Strikes is Lucky", "Enemies' Damage with Critical Strikes against you is Lucky"]),
        who("nasima", "Nasima", "Second Sight", &["You are Blind", "Blind does not affect your Light Radius", "25% more Melee Critical Strike Chance while Blinded"]),
    ]),
    ("Militant Faith", [
        who("maxarius", "Maxarius", "Transcendence", &["Armour applies to Fire, Cold and Lightning Damage taken from Hits instead of Physical Damage", "-15% to all maximum Elemental Resistances"]),
        who("dominus", "Dominus", "Inner Conviction", &["3% more Spell Damage per Power Charge", "Gain Power Charges instead of Frenzy Charges"]),
        who("avarius", "Avarius", "Power of Purpose", &["80% of Maximum Mana is Converted to twice that much Armour"]),
    ]),
    ("Elegant Hubris", [
        who("cadiro", "Cadiro", "Supreme Decadence", &["Life Recovery from Flasks also applies to Energy Shield", "30% less Life Recovery from Flasks"]),
        who("victario", "Victario", "Supreme Grandstanding", &["Nearby Allies and Enemies Share Charges with you", "Enemies Hitting you have 10% chance to gain an Endurance, Frenzy or Power Charge"]),
        who("caspiro", "Caspiro", "Supreme Ostentation", &["Ignore Attribute Requirements", "Gain no inherent bonuses from Attributes"]),
    ]),
    ("Heroic Tragedy", [
        who("vorana", "Vorana", "Black Scythe Training", &["Removes all Energy Shield", "Chance to Evade Hits is based off of 200% of your Ward instead of your Evasion Rating", "Physical Damage Reduction from Hits is based off of 200% of your Ward instead of your Armour"]),
        who("uhtred", "Uhtred", "Celestial Mathematics", &["While you have Unbroken Ward, your next non-channelling Attack you Use yourself breaks your Ward to gain Added Cold Damage equal to 25% of Ward"]),
        who("medved", "Medved", "The Unbreaking Circle", &["40% less Ward", "Ward has a 60% chance to not Break"]),
    ]),
];

/// The emblems that open the Domain of Timeless Conflict, and each faction's jewel.
pub const EMBLEMS: [(&str, &str); 5] = [
    ("Timeless Karui Emblem", "Lethal Pride"),
    ("Timeless Maraketh Emblem", "Brutal Restraint"),
    ("Timeless Eternal Emblem", "Elegant Hubris"),
    ("Timeless Templar Emblem", "Militant Faith"),
    ("Timeless Vaal Emblem", "Glorious Vanity"),
];

/// The Abyss conquest jewels: one lord each.
pub const ABYSS: [(&str, Conqueror); 5] = [
    ("Baleful Dominion", who("kurgal", "Kurgal", "Reconstructed Essence", &["Life Recoup also recovers Mana", "50% less recovery from Recoup"])),
    ("Destructive Aspiration", who("amanamu", "Amanamu", "The Loyal Few", &["Minions take 10% less Damage while you have a Zombie", "Minions deal 10% more Damage while you have a Skeleton", "Minions gain 10% of Non-Chaos Damage as extra Chaos Damage while you have a Spectre", "Maximum number of raised Spectres, Skeletons and Zombies is 1"])),
    ("Extinguishing Grasp", who("ulaman", "Ulaman", "Weighted Exchange", &["Take 15% more damage from Non-Critical Strikes", "Take 30% less damage from Critical Strikes"])),
    ("Festering Vengeance", who("tecrod", "Tecrod", "Overwhelming Hate", &["20% less maximum Life", "Increases and reductions to Maximum Life also apply to Maximum Rage at 20% Value"])),
    ("Reclaimed Malevolence", Conqueror { id: "zorath", name: "Zorath", keystone: None }),
];

const CONQUEST: &str = "explicit.pseudo_timeless_jewel_";
/// The conqueror a line searches, from its trade ids.
pub fn conqueror_of<'a>(ids: impl IntoIterator<Item = &'a String>) -> Option<&'a str> {
    ids.into_iter().find_map(|id| id.strip_prefix(CONQUEST))
}
