//! Which game, and the two tunings (tuning.ts). Values, not module state, so
//! both games can be built side by side.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Game {
    Poe1,
    Poe2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TuningId {
    #[default]
    Std,
    Woke,
}

pub type Rung = (Option<f64>, f64, f64, f64);

pub struct Tuning {
    pub slot_floor: [f64; 7],
    pub gear_ladder: [Rung; 7],
    pub kind_min_cards: [f64; 7],
    pub kind_min_uniques: [f64; 7],
    pub fragments_always: bool,
    pub currency_kept_until: f64,
    pub mechanic_kept_until: f64,
    pub tier_kept_until: f64,
    /// PoE 2 only: (level, chaos).
    pub currency_kept_min2: Option<(i64, f64)>,
    pub soft_cards: bool,
    pub soft_shows_all: bool,
    /// Per levelling step 1 to 5: the last level that shows it.
    pub lv_step_until: [f64; 6],
    pub lv_my_rares_until: f64,
    pub link5_until: f64,
    pub socket6_until: f64,
    pub rare_until: f64,
    pub flasks_off_from: f64,
    pub rare_jewels_off_from: f64,
    pub newest_flasks_until: f64,
    pub gold_small_off_from: f64,
}

const LADDER: [Rung; 7] = [
    (Some(18.0), 38.0, 54.0, 80.0),
    (Some(18.0), 44.0, 58.0, 80.0),
    (Some(18.0), 47.0, 60.0, 80.0),
    (Some(18.0), 50.0, 62.0, 80.0),
    (Some(31.0), 55.0, 64.0, 80.0),
    (Some(44.0), 60.0, 68.0, 80.0),
    (None, 65.0, 72.0, 80.0),
];

static WOKE: Tuning = Tuning {
    slot_floor: [0.05, 0.1, 0.2, 0.42, 0.9, 1.9, 4.0],
    gear_ladder: LADDER,
    kind_min_cards: [0.0, 0.0, 0.0, 2.0, 2.0, 2.0, 2.0],
    kind_min_uniques: [0.0, 0.0, 0.0, 5.0, 5.0, 5.0, 5.0],
    fragments_always: false,
    currency_kept_until: 3.0,
    mechanic_kept_until: 4.0,
    tier_kept_until: 4.0,
    currency_kept_min2: Some((3, 0.2)),
    soft_cards: true,
    soft_shows_all: false,
    lv_step_until: [-1.0, 1.0, 2.0, 3.0, 6.0, 6.0],
    lv_my_rares_until: 3.0,
    link5_until: 3.0,
    socket6_until: 3.0,
    rare_until: 2.0,
    flasks_off_from: 4.0,
    rare_jewels_off_from: 5.0,
    newest_flasks_until: 1.0,
    gold_small_off_from: 4.0,
};

static STD: Tuning = Tuning {
    kind_min_cards: [0.0; 7],
    kind_min_uniques: [0.0; 7],
    fragments_always: true,
    currency_kept_until: 4.0,
    currency_kept_min2: None,
    lv_step_until: [-1.0, 3.0, 4.0, 4.0, 4.0, 6.0],
    lv_my_rares_until: -1.0,
    link5_until: 4.0,
    rare_until: 3.0,
    newest_flasks_until: -1.0,
    gold_small_off_from: 7.0,
    slot_floor: [0.05, 0.1, 0.2, 0.42, 0.9, 1.9, 4.0],
    gear_ladder: LADDER,
    mechanic_kept_until: 4.0,
    tier_kept_until: 4.0,
    soft_cards: true,
    soft_shows_all: false,
    socket6_until: 3.0,
    flasks_off_from: 4.0,
    rare_jewels_off_from: 5.0,
};

impl TuningId {
    pub fn get(self) -> &'static Tuning {
        match self {
            TuningId::Std => &STD,
            TuningId::Woke => &WOKE,
        }
    }
}
