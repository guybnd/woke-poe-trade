// Settings search: the current value of a setting a result names, shown on
// the right of its row (settings polish pick A). Labels with no value here show
// none; module pages show On or Off from SettingsShell.
import type { Config } from '@/web/Config'
import type { Game } from '../game-profile'
import { priceUnitFor, priceUnitOptions } from '../ui/price-unit'
import { backdropPercent, parsePanelOpacity } from '../ui/see-through'

const LANGUAGE: Record<string, string> = { 'en': 'English', 'ru': 'Русский', 'cmn-Hant': '正體中文', 'ko': '한국어' }
const onOff = (v: boolean) => v ? 'On' : 'Off'
function storedRaw (key: string): string | null {
  try { return typeof localStorage === 'undefined' ? null : localStorage.getItem(key) } catch { return null }
}

function leagueOf (config: Config, game: Game): string | undefined {
  return game === 'poe2' ? config.woke?.poe2?.leagueId : config.leagueId
}

const VALUES: Record<string, (c: Config, game: Game) => string | null> = {
  'League': (c, g) => leagueOf(c, g) ?? null,
  'Private league': (c, g) => { const id = leagueOf(c, g) ?? ''; return /\(PL\d+\)$/.test(id) ? id : null },
  'Prices in': (c, g) => priceUnitOptions(g).find(o => o.unit === priceUnitFor(c, g))?.label ?? null,
  'Game language': (c, g) => g === 'poe1' ? LANGUAGE[c.language] ?? c.language : 'English',
  'Account name': c => c.accountName.trim() || 'Not set',
  // Read as panel-opacity.ts stores it, without loading that module's page styles here.
  'Panel opacity': () => `${parsePanelOpacity(storedRaw('woke.panelOpacity'))}%`,
  'Darken the game': c => `${backdropPercent(c.overlayBackground)}%`,
  'Stash scroll': c => onOff(c.stashScroll),
  'Restore clipboard': c => onOff(c.restoreClipboard),
  'Overlay ready notice': c => onOff(c.showAttachNotification),
  'Window title': c => c.windowTitle || null
}
VALUES.Transparency = VALUES['Panel opacity']
VALUES['See-through'] = VALUES['Panel opacity']
VALUES['Price unit'] = VALUES['Prices in']
VALUES['Ctrl + mouse wheel'] = VALUES['Stash scroll']

export function searchValue (config: Config, label: string, game: Game): string | null {
  const f = VALUES[label]
  return f ? f(config, game) : null
}
