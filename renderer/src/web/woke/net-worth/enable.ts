// Adds and removes the net worth module, widget, settings and hotkey. Loaded
// at startup while the stash reader is on (personal.ts), which is the default:
// the window and its settings load when they first open, so keep this small.
import { defineAsyncComponent } from 'vue'
import type { Widget } from '@/web/overlay/widgets'
import { registry } from '@/web/overlay/widget-registry'
import { AppConfig, pushHostConfig, saveConfig } from '@/web/Config'
import { addModule, removeModule } from '../modules'
import type { WokeModulesConfig } from '../modules'
import { addEditor, removeEditor } from '../editors'
import { addWidgetShortcuts, removeWidgetShortcuts } from '../shortcuts'
import { addPage, removePage } from '../settings/pages'
import { popupAnchor } from '../ui/window-anchor'
import { lazyWidget } from '../lazy-widget'
import type { WidgetComponent } from '../lazy-widget'
import { activeGame } from '../game'
import { NET_WORTH_MODULE, NET_WORTH_SPEC, NET_WORTH_TYPE, netWorthShortcuts, netWorthShortcutsPoe2 } from './widget'
import type { NetWorthWidget } from './widget'

const NetWorthEditor = defineAsyncComponent(() => import('./net-worth-editor.vue'))
// PoE 2 has no stash read with the site login: its Net worth is your sales
// only (pick C), from the PoE 2 trade site's history.
const poe2 = () => activeGame.value === 'poe2'
const WidgetNetWorth = lazyWidget(NET_WORTH_SPEC, () => import('./WidgetNetWorth.vue'))
const WidgetSalesPoe2 = lazyWidget(NET_WORTH_SPEC, () => import('./WidgetSalesPoe2.vue'))
let widget: WidgetComponent = WidgetNetWorth

type ConfigLike = { widgets: Widget[], woke?: WokeModulesConfig }

// place: also put a widget (hidden, with its dock icon) in config when there
// is none. Not at startup, where config may still be loading.
export function enableNetWorth (place: boolean) {
  widget = poe2() ? WidgetSalesPoe2 : WidgetNetWorth
  addModule({
    id: NET_WORTH_MODULE,
    name: 'Net worth',
    description: poe2() ? 'Your sales on the trade site' : 'Your stash value from your own tabs',
    group: 'economy',
    widgetTypes: [NET_WORTH_TYPE],
    icon: { fa: 'fas fa-scale-balanced', item: 'Mirror of Kalandra' },
    needs: ['log', 'prices', 'hotkeys', 'network'],
    optIn: true,
    games: ['poe1', 'poe2']
  }, 'disenchant')
  if (!registry.widgets.includes(widget)) registry.widgets.push(widget)
  addEditor(NET_WORTH_TYPE, NetWorthEditor)
  addWidgetShortcuts(NET_WORTH_TYPE, poe2() ? netWorthShortcutsPoe2 : netWorthShortcuts)
  addPage({
    id: 'net-worth',
    name: 'Net worth',
    group: 'modules',
    sub: 'Trade & prices',
    icon: { item: 'Mirror of Kalandra', fa: 'fas fa-scale-balanced' },
    description: poe2() ? 'Your sales on the trade site, once you sign in.' : 'Stash value from your own tabs, once you sign in.',
    modules: [NET_WORTH_MODULE],
    widgets: [NET_WORTH_TYPE],
    find: ['Net worth', 'Stash reader', 'Stash value', 'PoE 2 stash sync', 'Public tabs']
  }, 'market')
  if (place && placeWidget(AppConfig())) saveConfig()
}

export function saveNow () {
  saveConfig()
}

// Main's hotkeys and Client.txt reading follow the overlay's modules.
export function syncHost () {
  pushHostConfig()
}

export function disableNetWorth () {
  removePage('net-worth')
  removeWidgetShortcuts(NET_WORTH_TYPE)
  removeEditor(NET_WORTH_TYPE)
  const at = registry.widgets.indexOf(widget)
  if (at >= 0) registry.widgets.splice(at, 1)
  // A placed widget stays in config (hotkey, place) but counts as off.
  removeModule(NET_WORTH_MODULE)
}

// There is only ever one Net worth window: extras (say, one added from
// Settings while the reader was being turned on) go, the oldest stays.
// True when config changed.
export function dedupeWidgets (config: ConfigLike): boolean {
  const mine = config.widgets.filter(w => w.wmType === NET_WORTH_TYPE)
  if (mine.length < 2) return false
  const keep = mine.reduce((a, b) => (a.wmId < b.wmId ? a : b))
  config.widgets = config.widgets.filter(w => w.wmType !== NET_WORTH_TYPE || w === keep)
  return true
}

// True when config changed.
export function placeWidget (config: ConfigLike): boolean {
  if (config.widgets.some(w => w.wmType === NET_WORTH_TYPE)) return dedupeWidgets(config)
  const w: NetWorthWidget = {
    wmId: Math.max(0, ...config.widgets.map(w => w.wmId)) + 1,
    wmType: NET_WORTH_TYPE,
    wmTitle: 'Net worth',
    wmWants: 'hide',
    wmZorder: null,
    wmFlags: ['invisible-on-blur'],
    anchor: popupAnchor(),
    hotkey: null,
    dockIcon: true
  }
  config.widgets.push(w)
  return true
}
