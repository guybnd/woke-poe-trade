// PoE 2's item families for the list beside the price check (../family.ts),
// ahead of PoE 1's rules there. Loaded only for PoE 2 (web/woke/game.ts).
import type { Rule } from '../family'

const ending = (suffix: string) => () => `${suffix}","namespace":"ITEM"`
const starting = (prefix: string) => () => `"refName":"${prefix}`

// "Lesser Iron Rune", "Iron Rune", "Greater Iron Rune", "Perfect Iron Rune": one tier each.
const RUNE_TIER = /^(?:(Lesser|Greater|Perfect) )?[A-Z][a-z]+ Rune$/
// "Rune of Vitality", "Greater Rune of Alacrity", "Ancient Rune of Decay".
const RUNE_OF = /^(?:(Greater|Ancient) )?Rune of /
// "Farrul's Rune of the Hunt", "Fenumus' Rune of Agony".
const NAMED_RUNE = /^[A-Z][^']*'s? Rune of /
const ESSENCE_TIER = /^(Lesser|Greater|Perfect) Essence of /
const SPECIAL_ESSENCES = new Set(['Essence of Delirium', 'Essence of Horror', 'Essence of Hysteria', 'Essence of Insanity', 'Essence of the Abyss', 'Essence of the Breach'])
// Distilled emotions: "Liquid Envy", "Diluted Liquid Ire", "Ancient Potent Liquid Contempt"...
const EMOTION = /^(Ancient )?(?:(?:Diluted|Concentrated|Potent) )?Liquid (?!Verisium$)\w+$/
const BREACH = new Set(['Breach Splinter', 'Breachstone', 'Breachlord Sac'])

const TIER_LABEL: Record<string, string> = { Lesser: 'Lesser', Greater: 'Greater', Perfect: 'Perfect' }

export const POE2_FAMILY_RULES: Rule[] = [
  {
    needle: ending(' Rune'),
    key: ref => { const m = RUNE_TIER.exec(ref); return m ? (m[1] ?? 'plain') : null },
    label: tier => tier === 'plain' ? 'Runes' : `${TIER_LABEL[tier]} runes`
  },
  {
    needle: () => 'Rune of ',
    key: ref => { const m = RUNE_OF.exec(ref); return m ? (m[1] ?? 'plain') : null },
    label: tier => tier === 'plain' ? 'Rune of… runes' : `${tier} Rune of… runes`
  },
  {
    needle: () => ' Rune of ',
    key: ref => NAMED_RUNE.test(ref) ? 'named' : null,
    label: () => 'Named runes'
  },
  {
    needle: starting('Warding Rune of '),
    key: ref => ref.startsWith('Warding Rune of ') ? 'warding' : null,
    label: () => 'Warding runes'
  },
  {
    needle: ref => starting(`${ESSENCE_TIER.exec(ref)?.[1]?.concat(' ') ?? ''}Essence of `)(),
    key: ref => {
      const m = ESSENCE_TIER.exec(ref)
      if (m) return m[1]
      if (!ref.startsWith('Essence of ')) return null
      return SPECIAL_ESSENCES.has(ref) ? 'special' : 'plain'
    },
    label: tier => tier === 'plain' ? 'Essences' : tier === 'special' ? 'Special essences' : `${tier} essences`
  },
  {
    // Soul cores, the gods' ones ("Atziri's Soul Core of Alacrity") too.
    needle: () => 'Soul Core of ',
    key: ref => ref.includes('Soul Core of ') ? 'core' : null,
    label: () => 'Soul Cores'
  },
  {
    needle: () => 'Liquid ',
    key: ref => { const m = EMOTION.exec(ref); return m ? (m[1] ? 'ancient' : 'plain') : null },
    label: kind => kind === 'ancient' ? 'Ancient distilled emotions' : 'Distilled emotions'
  },
  {
    needle: ending(' Idol'),
    key: ref => /^[A-Z]\w+ Idol$/.test(ref) ? 'idol' : null,
    label: () => 'Idols'
  },
  {
    needle: starting('Idol of '),
    key: ref => ref.startsWith('Idol of ') ? 'named' : null,
    label: () => 'Idols of…'
  },
  {
    needle: ending(' Fragment'),
    key: ref => /(Crisis|Calamity) Fragment$/.test(ref) ? ref.split(' ').slice(-2)[0] : null,
    label: kind => `${kind} fragments`
  },
  {
    needle: ending('Verisium'),
    key: ref => /^(?:Exceptional |Liquid )?Verisium$/.test(ref) ? 'verisium' : null,
    label: () => 'Verisium'
  },
  {
    needle: () => 'Breach',
    key: ref => BREACH.has(ref) ? 'breach' : null,
    label: () => 'Breach'
  },
  {
    needle: ending(' Catalyst'),
    key: ref => ref.endsWith(' Catalyst') ? (ref.startsWith('Refined ') ? 'refined' : 'plain') : null,
    label: kind => kind === 'refined' ? 'Refined catalysts' : 'Catalysts'
  }
]
