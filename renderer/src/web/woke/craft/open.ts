// Opening Craft from elsewhere in the overlay: the price check's title bar
// (the checked item, as copied) and Ctrl + Space search (a base or a unique
// by name). Each hands Craft a game copy's text, the way the Craft key does.
import { AppConfig } from '@/web/Config'
import { Host } from '@/web/background/IPC'
import { isWidgetTypeOn } from '../modules'
import { CRAFT_DEFAULT_KEY, CRAFT_TARGET, CRAFT_TYPE, type CraftWidget } from './widget'

export { craftsCopy, craftsEntry, entryText } from './copy-text'

/** Whether the Craft tool is on (its module switched on in Settings). */
export const craftOn = () => isWidgetTypeOn(AppConfig(), CRAFT_TYPE)

/** The Craft key, as the player set it ("Alt + C"); null when they cleared it. */
export function craftKey (): string | null {
  const w = AppConfig<CraftWidget>(CRAFT_TYPE)
  return w ? w.hotkey : CRAFT_DEFAULT_KEY
}

/** Opens Craft on this text, as the Craft key's copy would. */
export function openCraft (clipboard: string, position: { x: number, y: number }) {
  Host.selfDispatch({ name: 'MAIN->CLIENT::item-text', payload: { clipboard, position, focusOverlay: true, target: CRAFT_TARGET } })
}
