// PoE 2's Trial of Chaos modifiers and Trial of the Sekhemas afflictions from
// the game's own tables, in the shape of public/data/poe2/trials.json
// (renderer/scripts/build-poe2-trials.mjs writes it; Ctrl+Space's trial guide
// rates them).
//
//   chaos: [{ name: 'Reduced Recovery II', family: 'Reduced Recovery', tier: 2,
//     text: '35% reduced Life, Mana, and Energy Shield Recovery Rate' }]
//   afflictions: [{ name: 'Honed Claws', major: false, text: 'Monsters deal 30% more Damage' }]
//
// UltimatumModifiers holds each Trial of Chaos modifier tier, worded.
// SanctumPersistentEffects holds the Sekhemas' boons, afflictions and pacts:
// EffectCategory 1 is a Minor Affliction, 3 a Major one. A few afflictions
// come in variants under one name ("Ghastly Scythe" by rooms left): each
// worded variant is its own row; a row the same as one before is left out.
// "UNUSED" rows never show.
import { unmark } from './poe2-mods.mjs'

const MINOR = 1
const MAJOR = 3

// The game's text as the trial shows it: markup off, "{0}" (a number the
// game fills in) as "#".
export function trialText (s) {
  return unmark(String(s ?? ''))
    .replace(/\r/g, '')
    .replace(/\{\d\}/g, '#')
    .replace(/[ \t]+/g, ' ')
    .replace(/\s*\n\s*/g, '\n')
    .trim()
}

/** @param game openGame('poe2') */
export async function poe2Trials (game) {
  if (game.game !== 'poe2') throw new Error('poe2Trials: PoE 2 only')
  const [modifiers, effects] = await Promise.all([
    game.table('UltimatumModifiers', ['Name', 'Tier', 'Description']),
    game.table('SanctumPersistentEffects', ['Name', 'EffectCategory', 'CurseDesc'])
  ])
  const chaos = []
  for (const m of modifiers) {
    const name = trialText(m.Name)
    const text = trialText(m.Description)
    if (!name || !text) continue
    // "Reduced Recovery II" is tier 2 of "Reduced Recovery".
    chaos.push({ name, family: name.replace(/ (?:I|II|III|IV|V|VI)$/, ''), tier: m.Tier, text })
  }
  const afflictions = []
  const seen = new Set()
  for (const e of effects) {
    if (e.EffectCategory !== MINOR && e.EffectCategory !== MAJOR) continue
    const name = trialText(e.Name)
    const text = trialText(e.CurseDesc)
    const key = `${name}\n${text}`
    if (!name || !text || /UNUSED/.test(name) || seen.has(key)) continue
    seen.add(key)
    afflictions.push({ name, major: e.EffectCategory === MAJOR, text })
  }
  return { chaos, afflictions }
}
