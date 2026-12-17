// Opens the Jewel searcher on its Forbidden Flame and Flesh tab (the search
// palette and the PoB builds window both do). The tab's own saved state stays
// in the Forbidden pair finder's old config.
import type { WidgetManager } from '@/web/overlay/interfaces'
import { AppConfig } from '@/web/Config'
import { openMegalo } from '../megalo/open'
import { FORBIDDEN_TYPE, initForbiddenWidget } from './widget'
import type { ForbiddenWidget } from './widget'

export function forbiddenConfig (): ForbiddenWidget {
  const config = AppConfig()
  let w = config.widgets.find(w => w.wmType === FORBIDDEN_TYPE) as ForbiddenWidget | undefined
  if (!w) {
    config.widgets.push(initForbiddenWidget(Math.max(0, ...config.widgets.map(w => w.wmId)) + 1))
    w = config.widgets[config.widgets.length - 1] as ForbiddenWidget
  }
  // Its old window filled in fields added later; it never mounts now.
  const c = w as unknown as Record<string, unknown>
  for (const [k, v] of Object.entries(initForbiddenWidget(w.wmId))) {
    if (k !== 'wmId' && k !== 'wmType' && c[k] == null) c[k] = v
  }
  return w
}

export function openForbidden (wm: WidgetManager, opts: { pobPath?: string, focus?: string } = {}) {
  const w = forbiddenConfig()
  if (opts.pobPath) Object.assign(w, { source: 'pob', pobPath: opts.pobPath })
  w.focus = opts.focus ?? null
  openMegalo(wm, { tab: 'forbidden' })
}
