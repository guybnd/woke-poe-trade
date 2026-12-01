// The hover card of a waystone or tablet mod row, shared by the Waystones,
// Tablets and Juice tabs.
import type { ModLine } from '../../ui/tooltip/mod-line-tip'
import { REWARD_WORD, rollText } from './waystone-rules'
import type { RewardKey, TabletMod, WaystoneFamily } from './waystone-rules'

export function waystoneTip (f: WaystoneFamily): ModLine {
  const adds = (Object.entries(f.rewards) as Array<[RewardKey, number]>).map(([k, v]) => `${v}% more ${REWARD_WORD[k]}`)
  return {
    head: f.source === 'desecrated' ? 'Desecrated waystone mod' : f.kind === 'P' ? 'Waystone prefix' : 'Waystone suffix',
    text: f.lines,
    notes: [f.tiers?.length ? `Rolls ${f.tiers.map(rollText).join(', ')}` : null, adds.length ? `Adds ${adds.join(', ')}` : null]
  }
}

export function tabletTip (t: TabletMod): ModLine {
  return {
    head: `Tablet ${t.kind === 'P' ? 'prefix' : 'suffix'}${t.name ? ` "${t.name}"` : ''}`,
    text: t.lines,
    notes: [t.rolls.length ? `Rolls ${rollText(t.rolls)}` : null, t.tablets ? `${t.tablets.join(', ')} Tablet only` : 'Every tablet type']
  }
}
