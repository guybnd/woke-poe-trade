// Opens the Jewel searcher (the search palette and the PoB builds window both
// do), on a tab when asked: the Forbidden Flame and Flesh tab is what the
// Forbidden pair finder was.
import type { WidgetManager } from '@/web/overlay/interfaces'
import { AppConfig } from '@/web/Config'
import { showWithOverlay } from '../dock/dock'
import { ensureWokeConfig, isWidgetTypeOn, setModuleOn } from '../modules'
import { MEGALO_TYPE, initMegaloWidget } from './widget'
import type { JewelTab, MegaloWidget } from './widget'

export function openMegalo (wm: WidgetManager, opts: { pobPath?: string, tab?: JewelTab } = {}) {
  const config = AppConfig()
  // Switched off: asking for it from a build page turns it back on.
  if (!isWidgetTypeOn(config, MEGALO_TYPE)) setModuleOn(ensureWokeConfig(config), 'megalo', true)
  let w = config.widgets.find(w => w.wmType === MEGALO_TYPE) as MegaloWidget | undefined
  if (!w) {
    config.widgets.push(initMegaloWidget(Math.max(0, ...config.widgets.map(w => w.wmId)) + 1))
    w = config.widgets[config.widgets.length - 1] as MegaloWidget
  }
  if (opts.tab) w.tab = opts.tab
  if (opts.pobPath && (opts.tab ?? 'megalo') === 'megalo') Object.assign(w, { source: 'pob', pobPath: opts.pobPath })
  showWithOverlay(wm, w.wmId)
  wm.bringToTop(w.wmId)
}
