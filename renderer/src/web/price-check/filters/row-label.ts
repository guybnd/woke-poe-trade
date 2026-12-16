// A stat row's label: the app's own string for its id where there is one (in
// the player's language, else English, as t() falls back), else the row's own
// text. PoE 2's own rows (Spirit, Augmentable Sockets, Gem Sockets) have no app
// string: their text, never the raw key "ITEM.RUNE_SOCKETS".
interface I18nLike {
  t: (key: string, list: unknown[]) => string
  te: (key: string, locale?: string) => boolean
}

export function rowLabel (i18n: I18nLike, id: string, text: string, roll?: { min: number | '' | undefined }): string {
  if (id === 'item.has_empty_modifier') return emptyModLabel(i18n, text, roll)
  return i18n.te(id) || i18n.te(id, 'en') ? i18n.t(id, ['#', '#']) : text
}

/** The open-affix search's count: the row's min, 1 when the box is empty. */
export function emptyModCount (roll?: { min: number | '' | undefined }): number {
  const n = roll?.min
  return typeof n === 'number' && n >= 1 ? Math.floor(n) : 1
}

// The open-affix row says how many open slots it searches for, as its min box
// does. A side's own row ("1 Empty Suffix", "1 Empty or Crafted Prefix") and
// PoE 2's have their own text; the app string's "1 Empty or Crafted Modifier"
// is for the either-side row.
function emptyModLabel (i18n: I18nLike, text: string, roll?: { min: number | '' | undefined }): string {
  const own = /^1 Empty (Modifier|(or Crafted )?(Prefix|Suffix))$/.test(text)
  const label = !own && (i18n.te('item.has_empty_modifier') || i18n.te('item.has_empty_modifier', 'en'))
    ? i18n.t('item.has_empty_modifier', ['#', '#'])
    : text
  const n = emptyModCount(roll)
  if (n === 1) return label
  return label.replace(/(^|\s)1(\s|$)/, `$1${n}$2`)
    .replace(/(Modifier|Prefix|Suffix)$/, w => w === 'Modifier' ? 'Modifiers' : `${w}es`)
}
