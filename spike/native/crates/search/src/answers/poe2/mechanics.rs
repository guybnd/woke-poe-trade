//! "breach", "delirium prices": what a league mechanic gives, the dearest first.
use super::*;
use crate::text::{letters_of, plain, rank};

/// Its rewards by their names only: poe.ninja files them wherever it likes.
struct Mechanic { id: &'static str, label: &'static str, icon: &'static str, groups: &'static [(&'static str, &'static str)], tips: &'static [&'static str] }
const ALL: [Mechanic; 8] = [
    Mechanic { id: "conquerors", label: "Conquerors", icon: "fas fa-chess-rook", groups: &[
        ("Forgemark metals, hides and gold", "^(Crimson|Sanguine|Sovereign) Iron$|^Sanguar (Resin|Thread|Oil)$|^(Scarlet|Incurable|Undying) Hide$|^(Vermilion|Auric|Eternal) Gold$|^Raw Bloodstone$"),
        ("Bloodvials", "^Bloodvial of "),
        ("Castles", "^Mark of Silas$"),
    ], tips: &["Forgemarks swap a modifier you pick; Sanguar Resin, Thread and Oil mark one whose tier the Reforging Bench can then raise.", "A Mark of Silas puts a Bloodmoon on a castle, draining its garrison power over time."] },
    Mechanic { id: "breach", label: "Breach", icon: "fas fa-hand-paper", groups: &[
        ("Catalysts", "^(Refined )?(Adaptive|Carapace|Chayula's|Esh's|Flesh|Necrotic|Neural|Reaver|Sibilant|Skittering|Tul's|Uul-Netol's|Xoph's) Catalyst$"),
        ("Wombgifts", "^(Banded|Lavish|Ornate|Revelatory|Signet) Wombgift$"),
        ("Splinters, Breachstones and keys", "^Breach Splinter$|^((Xoph|Tul|Esh|Uul-Netol|Chayula)'s )?((Charged|Enriched|Pure|Flawless) )?Breachstone$|^Breachlord Sac$|^Xesht's Reliquary Key$"),
    ], tips: &["Refined catalysts add quality to jewels, the plain ones to rings and amulets.", "300 Breach Splinters combine into a Revelatory Wombgift."] },
    Mechanic { id: "delirium", label: "Delirium", icon: "fas fa-cloud", groups: &[
        ("Liquid emotions", "^(Ancient )?((Diluted|Concentrated|Potent) )?Liquid (Ire|Guilt|Greed|Paranoia|Envy|Disgust|Despair|Fear|Suffering|Isolation|Contempt|Ferocity|Melancholy)$"),
        ("Simulacrum and keys", "^Simulacrum( Splinter)?$|^Raven's Reflection$|^Tangmazu's Reliquary Key$"),
    ], tips: &["Diluted and plain emotions drop anywhere; Potent ones from area level 65, Concentrated Fear, Suffering and Isolation from 69, 73 and 77.", "300 Simulacrum Splinters make a Simulacrum."] },
    Mechanic { id: "ritual", label: "Ritual", icon: "fas fa-skull", groups: &[
        ("Omens", "^Omen of "),
        ("The King in the Mists", "^An Audience with the King$|^Head of the King$|^Call of the Shadows$|^Petition Splinter$|^Ritualistic Reliquary Key$"),
    ], tips: &["Defer cheap rewards so expensive omens show up again on later altars.", "The Abyss omens (Light, the Necromancy ones and the rest) are on the Abyss card too."] },
    Mechanic { id: "expedition", label: "Expedition", icon: "fas fa-compass", groups: &[
        ("Logbooks and sagas", "^Expedition Logbook$|^(Aldur|Medved|Olroth|Uhtred|Vorana)'s Saga$"),
        ("Verisium and crests", "^((Exceptional|Corrupted|Founders|Mutated|Liquid) )?Verisium$|^(Medved|Vorana|Uhtred|Olroth)'s Crest of the (Circle|Scythe|Chalice|Sun)$"),
        ("Flux", r"^(Blazing|Chilling|Crackling|Void|Perfect) Flux$|^Thaumaturgic Flux \(Level [0-9]+\)$"),
        ("Artifacts", "^Exotic Coinage$|^(Black Scythe|Broken Circle|Order|Sun) Artifact$"),
        ("Boss keys", "^Olroth's Reliquary Key$|^The Triskelion Reforged$|^Shattered Triskelion$"),
    ], tips: &["Sagas are omens for your next logbook: Medved's, Vorana's, Uhtred's or Olroth's makes sure that one shows up in it, Aldur's adds special modifiers to its Grand Expedition areas."] },
    Mechanic { id: "abyss", label: "Abyss", icon: "fas fa-dungeon", groups: &[
        ("Omens", "^Omen of (Light|Abyssal Echoes|Sinistral Necromancy|Dextral Necromancy|Putrefaction|the Sovereign|the Liege|the Blackblooded)$"),
        ("Bones", "^(Gnawed|Preserved|Ancient) (Jawbone|Rib|Collarbone)$|^Preserved (Cranium|Vertebrae)$|^Altered Collarbone$"),
        ("Gazes", "^(Amanamu|Kurgal|Tecrod|Ulaman)'s Gaze$"),
        ("Kulemak", "^Kulemak's Invitation$"),
    ], tips: &["Sinistral Necromancy makes a bone add a prefix, Dextral a suffix; Omen of Light makes an Annulment take off a Desecrated modifier.", "Preserved and Ancient bones are worth taking; Gnawed ones sell for little."] },
    Mechanic { id: "ultimatum", label: "Trials", icon: "fas fa-dungeon", groups: &[
        ("Trial of Chaos", "^(Cowardly|Deadly|Victorious) Fate$|^Inscribed Ultimatum$|^The Trialmaster's Reliquary Key$"),
        ("Trial of the Sekhemas", "^(Djinn|Test of (Cunning|Strength|Time|Will)) Barya$|^Zarokh's Reliquary Key"),
    ], tips: &["Fates open the Trial of Chaos, Baryas the Trial of the Sekhemas: price them before running or selling."] },
    Mechanic { id: "citadels", label: "Citadels", icon: "fas fa-chess-rook", groups: &[
        ("Origin fragments", "^Origin (Core|Cradle|Spark)$"),
        ("Burning Monolith", "^(Ancient|Faded|Weathered) Crisis Fragment$|^(Primary|Secondary|Tertiary) Calamity Fragment$"),
        ("Arbiter key", "^The Arbiter's Reliquary Key$"),
    ], tips: &["The citadel bosses drop the Origin pieces: the Spark and the Cradle combine in the Tower of Origins, and the Core goes to its apex.", "Crisis fragments open the doors of the Burning Monolith, Calamity fragments its harder fight."] },
];

pub fn look_up(_: &World, typed: &str, ask: &Ask) -> Vec<Card> {
    const ROWS: usize = 6;
    const TOOL: &str = "woke-mechanics";
    let (q, cx) = (plain(typed), &ask.cx);
    let q = re!(" (prices?|mechanics?|league|loot|drops)$").replace(&q, "");
    let n = letters_of(&q);
    let Some(m) = ALL.iter().find(|m| n >= m.label.len().clamp(4, 5) && rank(m.label, &q) == Some(0)) else { return vec![] };
    let mut guessed = true;
    let mut c = Card::new(format!("poe2-mechanic:{}", m.id), "Atlas", format!("{} prices", m.label), "League mechanics", m.icon);
    for (label, names) in m.groups {
        let rows = cx.prices.like(&regex::Regex::new(names).expect("a fixed pattern"), ROWS);
        if rows.is_empty() { continue }
        guessed &= rows.iter().all(|r| r.guess);
        c = c.section(Section::rows(rows.iter().map(|r| { let row = Row::new(r.name).item(r.name).chaos(r.chaos).bulk(); if r.guess { row.note("est.").dim() } else { row } }).collect()).label(*label));
    }
    if c.sections.is_empty() { c = c.section(Section::line("No poe.ninja prices for it yet.")) }
    else if guessed { c.sections.insert(0, Section::line("No poe.ninja prices for it yet: est. is what it sold for in the last league's first days.")) }
    vec![c.section(Section::text(m.tips.iter().map(|t| t.to_string()).collect())).actions((cx.on)(TOOL).then(|| Action::tool("Open League mechanics", TOOL)))]
}
