// The game's own header bars and separators for a tooltip frame, per game
// (scripts/build-tooltip-art.mjs writes them; PoE 1's older frames came from
// the trade site). Shared by the hover tooltip (GameTooltip.vue) and the one
// drawn in place (TipInline.vue).
import { isPoe2Data } from '@/assets/data'

const POE1 = {
  single: new Set(['normal', 'magic', 'rare', 'unique', 'currency', 'relic', 'gem']),
  double: new Set(['rare', 'unique', 'relic']),
  separator: new Set(['normal', 'magic', 'rare', 'unique', 'currency', 'gem'])
}
// A PoE 2 gem has no bar: the game draws it as its skill tooltip (gemHead in
// GameTooltip.vue), its icon and name on the left, plain lines between sections.
const POE2_ALL = new Set(['normal', 'magic', 'rare', 'unique', 'currency', 'relic', 'quest'])
const POE2 = { single: POE2_ALL, double: POE2_ALL, separator: POE2_ALL }

/** The art's name for a tooltip frame: every gem colour shares the gem bar. */
export function artName (frame: string, relic = false): string {
  if (relic) return 'relic'
  return frame.startsWith('gem-') ? 'gem' : frame
}

/** The empty ring a PoE 2 skill gem's tooltip draws per support socket. */
export const SUPPORT_SOCKET_ART = '/images/item-frame/poe2/support-socket.png'

const dir = (poe2: boolean) => poe2 ? '/images/item-frame/poe2/' : '/images/item-frame/'

/** The header's background (ends fixed, middle repeated), or undefined for the plain colour band. */
export function headerArt (frame: string, double: boolean, opts: { relic?: boolean, poe2?: boolean } = {}) {
  const poe2 = opts.poe2 ?? isPoe2Data()
  const name = artName(frame, opts.relic)
  if (!(poe2 ? POE2 : POE1)[double ? 'double' : 'single'].has(name)) return undefined
  const file = (side: string) => `url(${dir(poe2)}header-${double ? 'double-' : ''}${name}-${side}.png)`
  return { backgroundImage: `${file('left')}, ${file('right')}, ${file('middle')}` }
}

/** The separator line between sections, as a CSS url, or undefined for the plain fading line. */
export function separatorArt (frame: string, opts: { relic?: boolean, poe2?: boolean } = {}) {
  const poe2 = opts.poe2 ?? isPoe2Data()
  // A PoE 2 gem: its skill tooltip's green divider (skill-tip.css sizes it).
  if (poe2 && frame.startsWith('gem-')) return `url(${dir(true)}skill-divider.png)`
  const name = artName(frame, opts.relic)
  if (!(poe2 ? POE2 : POE1).separator.has(name)) return undefined
  return `url(${dir(poe2)}separator-${name}.png)`
}
