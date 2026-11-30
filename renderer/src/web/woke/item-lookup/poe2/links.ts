// PoE 2's item pages: poe2wiki.net, poe2db.tw and Craft of Exile's PoE 2
// calculator (the same links Exiled Exchange 2 opens). Loaded only in PoE 2.
import type { LookupTab, UrlItem } from '../lookup'

const POE2DB_LANGS: Record<string, string> = {
  'en': 'us',
  'ru': 'ru',
  'cmn-Hant': 'tw',
  'ko': 'kr',
  'ja': 'jp',
  'de': 'de',
  'es': 'sp',
  'pt': 'pt',
  'fr': 'fr'
}

export function poe2LookupUrl (tab: LookupTab, item: UrlItem, language: string): string {
  const refName = item.info.refName
  switch (tab) {
    case 'wiki':
      return `https://www.poe2wiki.net/wiki/${encodeURIComponent(refName.replaceAll(' ', '_'))}`
    case 'poedb': {
      const slug = encodeURIComponent(refName.replaceAll("'", '').replaceAll(' ', '_'))
      return `https://poe2db.tw/${POE2DB_LANGS[language] ?? 'us'}/${slug}`
    }
    case 'coe':
      return `https://craftofexile.com/?game=poe2&eimport=${encodeURIComponent(item.rawText)}`
  }
}
