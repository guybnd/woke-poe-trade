import type { Widget } from '@/web/overlay/widgets'

// One made from the tool list starts bare, and a config can lack fields added
// later: fill in whatever is missing, keeping what's there. `nullIsSet`: a null
// was put there on purpose (a hotkey cleared) and stays.
export function fillDefaults<W extends Widget> (config: W, init: (wmId: number) => W, opts: { nullIsSet?: boolean } = {}): void {
  const c = config as unknown as Record<string, unknown>
  const defaults = init(config.wmId) as unknown as Record<string, unknown>
  const fresh = !Array.isArray(c.wmFlags) || (c.wmFlags as string[]).includes('uninitialized')
  for (const [k, v] of Object.entries(defaults)) {
    if (k === 'wmId' || k === 'wmType' || k === 'wmWants' || k === 'wmZorder') continue
    const missing = opts.nullIsSet ? c[k] === undefined : c[k] == null
    if (missing || (fresh && (k === 'wmFlags' || k === 'wmTitle'))) c[k] = v
  }
}
