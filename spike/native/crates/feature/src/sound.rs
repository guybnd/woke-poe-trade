//! The short sounds that call you back, made and not loaded: the same notes as
//! trade/WidgetTrade.vue, trade-searches and stacked-decks/sound.ts play.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound { Whisper, LiveSearch, BigCard }

struct Note { freq: f64, sharp: bool, /** Seconds. */ at: f64, gain: f64, rise: f64, fade: f64, end: f64 }
const RATE: u32 = 44_100;
/// A sound device that was asleep swallows the first moment.
const LEAD: f64 = 0.15;

impl Sound {
    fn notes(self) -> Vec<Note> {
        let one = |freq, gain, fade| vec![Note { freq, sharp: false, at: 0., gain, rise: 0., fade, end: fade }];
        match self {
            Sound::Whisper => one(660., 0.12, 0.4),
            Sound::LiveSearch => one(880., 0.15, 0.35),
            Sound::BigCard => [660., 880., 1320.].into_iter().enumerate().map(|(i, freq)| Note { freq, sharp: true, at: i as f64 * 0.09, gain: 0.12, rise: 0.02, fade: 0.35, end: 0.36 }).collect(),
        }
    }
    /// As a .wav file.
    pub fn wav(self) -> Vec<u8> {
        let notes = self.notes();
        let long = LEAD + notes.iter().map(|n| n.at + n.end).fold(0., f64::max);
        let count = (long * f64::from(RATE)) as u32;
        let mut out = Vec::with_capacity(44 + count as usize * 2);
        let word = |out: &mut Vec<u8>, v: u32| out.extend(v.to_le_bytes());
        out.extend(b"RIFF");
        word(&mut out, 36 + count * 2);
        out.extend(b"WAVEfmt ");
        word(&mut out, 16);
        out.extend([1, 0, 1, 0]);
        word(&mut out, RATE);
        word(&mut out, RATE * 2);
        out.extend([2, 0, 16, 0]);
        out.extend(b"data");
        word(&mut out, count * 2);
        for i in 0..count {
            let t = f64::from(i) / f64::from(RATE) - LEAD;
            let v: f64 = notes.iter().map(|n| n.sample(t - n.at)).sum();
            out.extend(((v.clamp(-1., 1.) * f64::from(i16::MAX)) as i16).to_le_bytes());
        }
        out
    }
}
impl Note {
    fn sample(&self, t: f64) -> f64 {
        if t < 0. || t > self.end { return 0. }
        // From one loudness to another by equal steps in ratio, as Web Audio does.
        let between = |a: f64, b: f64, s: f64| a * (b / a).powf(s.clamp(0., 1.));
        let loud = if t < self.rise { between(0.0001, self.gain, t / self.rise) } else { between(self.gain, 0.001, (t - self.rise) / (self.fade - self.rise)) };
        let turn = (t * self.freq).fract();
        let wave = if self.sharp { 1. - 4. * ((turn + 0.25).fract() - 0.5).abs() } else { (turn * std::f64::consts::TAU).sin() };
        loud * wave
    }
}
