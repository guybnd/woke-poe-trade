// A stat row's label: the app's own string for its id where there is one (in
// the player's language, else English, as t() falls back), else the row's own
// text. PoE 2's own rows (Spirit, Augmentable Sockets, Gem Sockets) have no app
// string: their text, never the raw key "ITEM.RUNE_SOCKETS".
interface I18nLike {
  t: (key: string, list: unknown[]) => string
  te: (key: string, locale?: string) => boolean
}

export function rowLabel (i18n: I18nLike, id: string, text: string): string {
  return i18n.te(id) || i18n.te(id, 'en') ? i18n.t(id, ['#', '#']) : text
}
