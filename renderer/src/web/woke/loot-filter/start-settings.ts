import { inject, watch } from 'vue'
import type { WidgetManager } from '@/web/overlay/interfaces'
import { configTaken } from '../shared/apply-config'
import { activeGame } from '../game'
import { lootGame } from './loot-game'
import { initLootFilterWidget, normalizeLootFilterWidget } from './widget'
import type { LootFilterWidget } from './widget'

/** What the saved settings lack is filled in as the widget comes up, and again
 *  with each config that comes in. */
export function useStartSettings (props: Readonly<{ config: LootFilterWidget }>) {
  const wm = inject<WidgetManager>('wm')!
  // The loot filter's own copy of the game, for its pure modules (loot-game.ts).
  lootGame.value = activeGame.value

  if (props.config.wmFlags[0] === 'uninitialized') {
    initLootFilterWidget(props.config)
    // A new filter starts with the Loot and Equipment tabs on, in both games
    // (PoE 2 scores its rares too: v9 turned them on for saved configs).
    props.config.presets.currency.on = true
    props.config.presets.weights.on = true
    wm.show(props.config.wmId)
  }
  normalizeLootFilterWidget(props.config)
  // This game's first start (game-fields.ts): the Loot tab on, as a new filter.
  if (props.config.lootFresh) {
    props.config.presets.currency.on = true
    props.config.presets.weights.on = true
    // Your own rules from the old PoE 2 filter come along (the same rule builder).
    const old = (props.config as { poe2Loot?: { rules?: LootFilterWidget['rules'] } }).poe2Loot?.rules
    if (activeGame.value === 'poe2' && old?.length && !props.config.rules.length) props.config.rules = JSON.parse(JSON.stringify(old))
    delete props.config.lootFresh
  }
  // Left over if the app closed while the sample card was open.
  if (props.config.wmZorder === 'exclusive') props.config.wmZorder = null
  props.config.wmFlags = props.config.wmFlags.filter(f => f !== 'hide-on-blur')
  // Settings can bring in a whole new config; fill in any new fields, before
  // anything reads them.
  watch([() => props.config, configTaken], ([c]) => { normalizeLootFilterWidget(c) }, { flush: 'sync' })
}
