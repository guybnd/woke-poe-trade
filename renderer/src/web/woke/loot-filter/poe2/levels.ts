// NeverSink's strictness levels: the same seven in PoE 2 as in PoE 1.
export { LEVEL_NAMES, LEVEL_SHORT } from '../strictness'
export const LEVELS_COUNT = 7

// NeverSink's PoE 2 style folders ('' = his default look), as main's list.
export const STYLES2 = ['', 'AURA', 'COBALT', 'CUSTOMSOUNDS', 'DARKMODE', 'MYTHIC', 'VAAL', 'ZEN']
export const styleName = (s: string) => !s ? 'Default' : s === 'CUSTOMSOUNDS' ? 'Custom sounds' : s[0] + s.slice(1).toLowerCase()
