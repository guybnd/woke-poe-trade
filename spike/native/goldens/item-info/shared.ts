import fs from 'fs'
import path from 'path'
import { gzipSync } from 'zlib'
import * as Data from '@/assets/data'
import { parseClipboard } from '@/parser'
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { canCraft, lookupKeyAction, lookupTabs, lookupUrl, namePlateItem, panelKey, useGameCraftable, useGameLookupUrl } from '@/web/woke/item-lookup/lookup'
import type { LookupKeys, PanelTab } from '@/web/woke/item-lookup/lookup'
import { poe2Craftable, poe2LookupUrl } from '@/web/woke/item-lookup/poe2/links'
import { isMapLike } from '@/web/woke/map-mods/check'
import { fixture, fixtureFiles, loadGameData } from '../../../../renderer/test/helpers/game-data'

const TABS = ['wiki', 'poedb', 'coe'] as const
const PLATES = [
  'Item Class: Belts\r\nRarity: Unique\r\nMade Up Cord\r\nLeather Belt\r\n--------\r\nItem Level: 84\r\n',
  'Rarity: Rare\nDoom Loop\nLeather Belt\n--------\nItem Level: 84', 'Rarity: Unique\nMade Up Cord', 'Rarity: Normal\nSuperior Made Up Belt\n--------\nQuality: +20%',
  'Rarity: Normal\nSuperior Exceptional Made Up Shield', 'Rarity: Rare\nDoom Loop\nExceptional Made Up Shield\n--------', 'Rarity: Unique\n<<set:MS>><<set:M>><<set:S>>Made Up Cord',
  'Rarity: Unique\n<if:MS>{Made Up}<elif:FS>{Other}<else>{Third} Cord', 'Rarity: Magic\nSmouldering Made Up Belt of the Whale\n--------\nItem Level: 84', 'Rarity: Magic\r\nMade Up Belt\r\n--------\r\nUnidentified\r\n',
  'Rarity: Magic\nMade Up Belt\n--------\nUnidentified (Tier 3)', 'Item Class: Rings\nRarity: Rare\nYou cannot use this item. Its stats will be ignored\n--------\nDoom Loop\nMade Up Ring\n--------', 'Rarity: Currency\nMade Up Orb?', 'Rarity: Normal\nMade Up Stone (Tier 4)',
  "Rarity: Unique\nThe Maker's Größe & Co", 'hello', 'Rarity: Rare\n--------', '', 'Item Class: Rings', 'Rarity: \nX'
]
const KEYS: LookupKeys[] = [{ wiki: 'Alt + W', poedb: null, coe: 'Alt + C', bookmarks: null }, { wiki: 'Alt + W', poedb: 'F5', coe: null, bookmarks: 'Alt + B' }, { wiki: 'Ctrl + Alt + W', poedb: 'Ctrl + Alt + W', coe: 'F5', bookmarks: 'F5' }]

export async function write (game: 'poe1' | 'poe2', dirs: string[]) {
  const poe2 = game === 'poe2'
  if (poe2) {
    Data.useGameData('poe2')
    useGameLookupUrl(poe2LookupUrl)
    useGameCraftable(poe2Craftable)
  }
  await loadGameData()
  if (poe2) useGameReader(POE2_READER)
  const out: unknown[] = []
  const texts = [...PLATES, ...dirs.flatMap(d => fixtureFiles(d, '.txt').map(f => fixture(`${d}/${f}`)))]
  for (const text of texts) {
    const item = parseClipboard(text).unwrapOr(null)
    const plate = namePlateItem(text)
    const as = item?.weaponAS
    const phys = Math.round((as ?? 0) * (item?.weaponPHYSICAL ?? 0)), elem = Math.round((as ?? 0) * (item?.weaponELEMENTAL ?? 0))
    out.push({
      text,
      item: item && {
        name: item.info.name, urls: TABS.map(t => lookupUrl(t, item)), craft: canCraft(item), tabs: TABS.map(t => lookupTabs(item, t)),
        dps: as ? [phys, elem, phys + elem] : null, dust: item.dustEquivalent || null, map: isMapLike(item), similar: JSON.stringify(item.info.name)
      },
      plate: plate && { name: plate.info.name, urls: TABS.map(t => lookupUrl(t, plate)), tabs: TABS.map(t => lookupTabs(plate, t)) }
    })
  }
  for (const k of [null, '', 'Alt + W', 'Ctrl + W', 'Ctrl + Shift + X', 'Shift + Alt + X', 'Ctrl + Shift + Alt + X', 'F5', 'F12', 'W', 'Shift + W', '5', 'Space', 'Enter', 'Alt', 'F', 'Shift + F5']) out.push({ inner: k, is: panelKey(k) })
  for (const keys of KEYS) {
    for (const tabs of [['wiki', 'poedb', 'coe'], ['wiki', 'poedb'], []] as Array<Array<typeof TABS[number]>>) {
      for (const now of ['wiki', 'poedb', 'coe', 'page', 'bookmarks'] as PanelTab[]) {
        for (const key of ['Alt + W', 'F5', 'Alt + C', 'Alt + B', 'Ctrl + Alt + W', 'Alt + Q']) out.push({ keys, tabs, now, key, does: lookupKeyAction(key, now, tabs, keys) })
      }
    }
  }
  fs.writeFileSync(path.join(__dirname, `item-info-${game}.ndjson.gz`), gzipSync(out.map(l => JSON.stringify(l)).join('\n') + '\n', { level: 9 }))
  console.log(`${game}: ${out.length} lines, ${texts.length} items`)
}
