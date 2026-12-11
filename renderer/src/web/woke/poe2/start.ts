// PoE 2's own parts, plugged into the shared tools at startup (web/woke/game.ts).
// Its own chunk, so PoE 1's startup JS never carries these imports. Each part
// is a chunk of its own too: one that fails to load leaves the PoE 1 default,
// and the overlay still opens.
export async function startPoe2 (): Promise<void> {
  // PoE 2's item reader.
  try {
    const [{ POE2_READER }, { useGameReader }] = await Promise.all([import('@/parser/poe2/steps'), import('@/parser/Parser')])
    useGameReader(POE2_READER)
  } catch (e) {
    console.warn('[game] could not load the PoE 2 item reader', e)
  }
  // The small unit the player picked for PoE 2's prices (exalts unless chaos).
  try {
    const [{ poe2SmallUnit }, { setSmallUnitPick }, { onConfigTaken }] = await Promise.all([
      import('@/web/price-check/trade/poe2-currency'), import('../ui/small-unit'), import('@/web/Config')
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
      import('../related-family/poe2/family'), import('../related-family/family')
    ])
    usePoe2PriceRows(POE2_PRICE_ROWS)
    usePoe2FamilyRules(POE2_FAMILY_RULES)
  } catch (e) {
    console.warn('[game] could not load the PoE 2 price check rows', e)
  }
  // Pictures for items its data has none for yet, learned from poe.ninja and listings.
  try {
    const { startListedArt } = await import('../ui/poe2/listed-art')
    startListedArt()
  } catch (e) {
    console.warn('[game] could not load the PoE 2 listed art', e)
  }
  // Its Client.txt reader too: zone names come from scene lines there.
  try {
    const [{ poe2LogEvent }, { useLogReader }] = await Promise.all([import('./client-log'), import('../campaign/log-parse')])
    useLogReader(poe2LogEvent)
  } catch (e) {
    console.warn('[game] could not load the PoE 2 log reader', e)
  }
  // The run timer's acts and interludes, and its own runs and PB.
  try {
    const [{ POE2_RUN_RULES }, { useRunRules }] = await Promise.all([import('./run-timer'), import('../campaign/run-timer')])
    useRunRules(POE2_RUN_RULES)
  } catch (e) {
    console.warn('[game] could not load the PoE 2 run timer', e)
  }
  // Which areas are waystone maps and hideouts, from PoE 2's area table.
  try {
    const { usePoe2AreaRules } = await import('./area-rules')
    await usePoe2AreaRules()
  } catch (e) {
    console.warn('[game] could not load the PoE 2 area rules', e)
  }
  // And the trade assistant's: trade2's bulk whispers and currency tags.
  try {
    const [{ POE2_TRADE_READER }, { useTradeReader }] = await Promise.all([import('../trade/poe2/trade-lines'), import('../trade/whispers')])
    useTradeReader(POE2_TRADE_READER)
  } catch (e) {
    console.warn('[game] could not load the PoE 2 trade reader', e)
  }
  // Toolkit health: PoE 2's Client.txt and settings file found or not.
  import('./game-health').then(m => { m.watchPoe2Files() }).catch(e => { console.warn('[game] could not load the PoE 2 file check', e) })
  // Item info's wiki, poedb and Craft of Exile links go to PoE 2's sites.
  try {
    const [{ poe2LookupUrl, poe2Craftable }, { useGameLookupUrl, useGameCraftable }] = await Promise.all([import('../item-lookup/poe2/links'), import('../item-lookup/lookup')])
    useGameLookupUrl(poe2LookupUrl)
    useGameCraftable(poe2Craftable)
  } catch (e) {
    console.warn('[game] could not load the PoE 2 item links', e)
  }
}
