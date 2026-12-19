// Right-click on any price: "Prices in" Exalted / Chaos / Divines (PoE 1:
// Chaos / Divines). A pick here is the same as Settings > General's: it is
// saved, and every window switches (Guy's pick "where" A, 2026-12-19).
import { AppConfig, saveConfig, saveConfigQuietly } from '@/web/Config'
import { activeGame } from '../game'
import { coinSrc } from './coins'
import { menuState, offerMenuEntries, refreshMenu, setPriceMenu, type MenuEntry } from './layer'
import { priceUnitOptions, setPriceUnitFor } from './price-unit'
import { priceUnit, setSmallUnitPick, type PriceUnit } from './small-unit'

const COIN: Record<PriceUnit, 'ex' | 'chaos' | 'div'> = { ex: 'ex', chaos: 'chaos', div: 'div' }

/** Makes `unit` the player's unit for this game: saved, and shown everywhere. */
export function pickPriceUnit (unit: PriceUnit): void {
  setPriceUnitFor(AppConfig(), activeGame.value, unit)
  setSmallUnitPick(unit)
  saveConfig()
  // saveConfig waits while the item check is open: this pick mustn't.
  if (AppConfig().widgets.some(w => w.wmZorder === 'exclusive' && w.wmWants === 'show')) saveConfigQuietly()
}

/** The menu's lines: a "Prices in" heading over a switch with every unit. */
export function priceUnitEntries (): MenuEntry[] {
  const options = priceUnitOptions(activeGame.value)
  // PoE 1 has no exalts: an unset pick there reads as chaos.
  const cur = activeGame.value === 'poe1' && priceUnit.value === 'ex' ? 'chaos' : priceUnit.value
  const sw: MenuEntry = {
    switch: true,
    options: options.map(o => ({
      label: o.label,
      img: coinSrc(COIN[o.unit]),
      on: o.unit === cur,
      title: `Show prices in ${o.label.toLowerCase()}, in every window`,
      action: () => {
        pickPriceUnit(o.unit)
        // Redraw the open menu with the new unit lit.
        const m = menuState.value
        if (m) {
          const fresh = priceUnitEntries()
          m.items = m.items.map(it => 'switch' in it && it === sw ? fresh[1] : it)
          refreshMenu()
        }
      }
    }))
  }
  return [{ separator: true, heading: 'Prices in', headingIcon: 'fas fa-coins' }, sw]
}

setPriceMenu(priceUnitEntries)

/** A right-click that offers the switch (WPrice goes through layer.ts). */
export function offerPriceUnit (e: MouseEvent): void {
  offerMenuEntries(e, priceUnitEntries)
}
