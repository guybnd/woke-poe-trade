// Which game the overlay is for this start (main/src/woke/game.ts picks it).
// In PoE 2, only the tools that work there are listed: the rest leave every
// list (rail, dock, Ctrl+Space, Settings, presets) and their windows aren't
// mounted, with their settings kept for PoE 1.
import { shallowRef } from 'vue'
import { Host } from '@/web/background/IPC'
import { hostRequest } from './shared/host'
import { limitModules } from './modules'
import { useGameData } from '@/assets/data'
import { setNewsGame } from './tab-bar/news'
import { GAME_PROFILES, gameStoreName, toolGames, type Game, type GameChoice, type GameProfile } from './game-profile'

export type { Game, GameChoice, GameProfile } from './game-profile'

export const activeGame = shallowRef<Game>('poe1')
export const gameChoice = shallowRef<GameChoice>('auto')

// This start's game: its folders, sites and log hook.
export const gameProfile = (): GameProfile => GAME_PROFILES[activeGame.value]

// A doc collection (woke-docs/<collection>) for this start's game: PoE 1 keeps
// the name, PoE 2 gets its own ("session-story-poe2"), like gameDataDir in main.
export const gameCollection = (name: string): string => gameStoreName(name, activeGame.value)

// Each tool lists the games it works in (ModuleDef.games; none = PoE 1 only).
// A tool joins PoE 2 as it's ported (WOKEPOET-729) by adding 'poe2' there.
export function hideForGame (game: Game) {
  if (game !== 'poe1') limitModules(m => toolGames(m).includes(game))
}

// Runs once at startup, before the overlay mounts.
export async function loadGame (): Promise<void> {
  if (!Host.isElectron) return
  try {
    const r = await hostRequest('game', null, 5000)
    activeGame.value = r.game === 'poe2' ? 'poe2' : 'poe1'
    gameChoice.value = r.choice
  } catch {}
  hideForGame(activeGame.value)
  setNewsGame(activeGame.value)
  useGameData(activeGame.value)
  // PoE 2's item reader, as its own chunk: PoE 1 never loads it.
  // A chunk that fails to load leaves PoE 1's reader; the overlay still opens.
  if (activeGame.value === 'poe2') {
    try {
      const [{ POE2_READER }, { useGameReader }] = await Promise.all([import('@/parser/poe2/steps'), import('@/parser/Parser')])
      useGameReader(POE2_READER)
    } catch (e) {
      console.warn('[game] could not load the PoE 2 item reader', e)
    }
    // The small unit the player picked for PoE 2's prices (exalts unless chaos).
    try {
      const [{ poe2SmallUnit }, { setSmallUnitPick }, { onConfigTaken }] = await Promise.all([
        import('@/web/price-check/trade/poe2-currency'), import('./ui/small-unit'), import('@/web/Config')
      ])
      // Now if the config is in, and on every config after (it may load later,
      // Settings' Undo puts an old one back).
      onConfigTaken(c => setSmallUnitPick(poe2SmallUnit(c)))
    } catch (e) {
      console.warn('[game] could not read the PoE 2 price unit', e)
    }
    // The price check's PoE 2 rows and chips (Grants Skill, Spirit, runes, Sanctified...)
    // and the families beside it (runes by tier, essences, soul cores...).
    try {
      const [{ POE2_PRICE_ROWS }, { usePoe2PriceRows }, { POE2_FAMILY_RULES }, { usePoe2FamilyRules }] = await Promise.all([
        import('@/web/price-check/filters/poe2/rows'), import('@/web/price-check/filters/poe2-hooks'),
        import('./related-family/poe2/family'), import('./related-family/family')
      ])
      usePoe2PriceRows(POE2_PRICE_ROWS)
      usePoe2FamilyRules(POE2_FAMILY_RULES)
    } catch (e) {
      console.warn('[game] could not load the PoE 2 price check rows', e)
    }
    // Pictures for items its data has none for yet, learned from poe.ninja and listings.
    try {
      const { startListedArt } = await import('./ui/poe2/listed-art')
      startListedArt()
    } catch (e) {
      console.warn('[game] could not load the PoE 2 listed art', e)
    }
    // Its Client.txt reader too: zone names come from scene lines there.
    try {
      const [{ poe2LogEvent }, { useLogReader }] = await Promise.all([import('./poe2/client-log'), import('./campaign/log-parse')])
      useLogReader(poe2LogEvent)
    } catch (e) {
      console.warn('[game] could not load the PoE 2 log reader', e)
    }
    // The run timer's acts and interludes, and its own runs and PB.
    try {
      const [{ POE2_RUN_RULES }, { useRunRules }] = await Promise.all([import('./poe2/run-timer'), import('./campaign/run-timer')])
      useRunRules(POE2_RUN_RULES)
    } catch (e) {
      console.warn('[game] could not load the PoE 2 run timer', e)
    }
    // Which areas are waystone maps and hideouts, from PoE 2's area table.
    try {
      const { usePoe2AreaRules } = await import('./poe2/area-rules')
      await usePoe2AreaRules()
    } catch (e) {
      console.warn('[game] could not load the PoE 2 area rules', e)
    }
    // And the trade assistant's: trade2's bulk whispers and currency tags.
    try {
      const [{ POE2_TRADE_READER }, { useTradeReader }] = await Promise.all([import('./trade/poe2/trade-lines'), import('./trade/whispers')])
      useTradeReader(POE2_TRADE_READER)
    } catch (e) {
      console.warn('[game] could not load the PoE 2 trade reader', e)
    }
    // Toolkit health: PoE 2's Client.txt and settings file found or not.
    import('./poe2/game-health').then(m => { m.watchPoe2Files() }).catch(e => { console.warn('[game] could not load the PoE 2 file check', e) })
    // Item info's wiki, poedb and Craft of Exile links go to PoE 2's sites.
    try {
      const [{ poe2LookupUrl, poe2Craftable }, { useGameLookupUrl, useGameCraftable }] = await Promise.all([import('./item-lookup/poe2/links'), import('./item-lookup/lookup')])
      useGameLookupUrl(poe2LookupUrl)
      useGameCraftable(poe2Craftable)
    } catch (e) {
      console.warn('[game] could not load the PoE 2 item links', e)
    }
  }
}
