// Every right-click menu row shows an icon in a small framed square (Guy's pick A,
// 2026-12-17). A row that names its own icon keeps it; the rest get one from the
// first words of their label, so the ~150 rows across the app need no hand edits.
// Font Awesome 6 class names.

// First match wins, so the more specific words come first.
const BY_WORD: Array<[RegExp, string]> = [
  [/^(copy|copied)\b.*\b(regex|search)\b|stash search/i, 'fas fa-box-archive'],
  [/^copy\b|\bcopy\b/i, 'fas fa-copy'],
  [/^search only\b/i, 'fas fa-magnifying-glass'],
  [/^(search|find|look up|price check)\b/i, 'fas fa-magnifying-glass'],
  [/^(open|show) (on|in) (poe\.?ninja|the wiki|trade|the trade site|pathofexile)/i, 'fas fa-arrow-up-right-from-square'],
  [/^open\b/i, 'fas fa-arrow-up-right-from-square'],
  [/^(remove|delete|forget|drop)\b/i, 'fas fa-trash'],
  [/^(clear|reset)\b/i, 'fas fa-xmark'],
  [/^(undo|restore|put back|back to)\b/i, 'fas fa-rotate-left'],
  [/^(rename|edit)\b/i, 'fas fa-pen'],
  [/^(unpin)\b/i, 'fas fa-thumbtack-slash'],
  [/^(pin|keep on top)\b/i, 'fas fa-thumbtack'],
  [/^(split|show the mod)/i, 'fas fa-code-branch'],
  [/\bhide\b|^never show\b/i, 'fas fa-eye-slash'],
  [/^(show|reveal)\b|\bshow$/i, 'fas fa-eye'],
  [/^(never|exclude|block|ignore)\b/i, 'fas fa-ban'],
  // Never a ✓ here: in a menu a ✓ means "the one chosen".
  [/^always\b/i, 'fas fa-thumbtack'],
  [/^(tick|include)\b/i, 'fas fa-plus'],
  [/^move to (a )?folder\b/i, 'fas fa-folder-open'],
  [/^(move|send) (up|to the top)\b/i, 'fas fa-arrow-up'],
  [/^(move|send) (down|to the bottom)\b/i, 'fas fa-arrow-down'],
  [/^(move|send)\b/i, 'fas fa-arrow-right'],
  [/^(add|new)\b/i, 'fas fa-plus'],
  [/^(duplicate|clone)\b/i, 'far fa-clone'],
  [/^fold\b/i, 'fas fa-compress'],
  [/^(change to|price as|swap)\b/i, 'fas fa-right-left'],
  [/^my roll\b/i, 'fas fa-crosshairs'],
  [/\b(under|lower|bottom)\b/i, 'fas fa-arrow-down'],
  [/\b(over|higher|top|next tier up)\b/i, 'fas fa-arrow-up'],
  [/^all tiers\b/i, 'fas fa-layer-group'],
  [/^(sell|list|price)\b/i, 'fas fa-coins'],
  [/\bfractured\b/i, 'fas fa-gem'],
  [/^(export|share)\b/i, 'fas fa-share-from-square'],
  [/^(import|paste)\b/i, 'fas fa-paste'],
  [/^(refresh|reload|rescan|scan)\b/i, 'fas fa-arrows-rotate'],
  [/^(settings|options)\b/i, 'fas fa-gear'],
  [/^(help|what)\b/i, 'fas fa-circle-question'],
  [/^(close|dismiss)\b/i, 'fas fa-xmark'],
  [/^(mod text|text)\b/i, 'fas fa-copy']
]

/** The icon for a row that names none: from its label, else a small dot. */
export function autoIcon (label: string): string {
  for (const [re, icon] of BY_WORD) if (re.test(label)) return icon
  return 'fas fa-circle w-menu-dot'
}

// A heading's own small icon, beside its gold words.
const HEADINGS: Array<[RegExp, string]> = [
  [/^search/i, 'fas fa-magnifying-glass'],
  [/^(min|max|range|roll)/i, 'fas fa-sliders'],
  [/^next price checks|^tick/i, 'fas fa-rotate-right'],
  [/^copy/i, 'fas fa-copy'],
  [/^price as|^swap/i, 'fas fa-right-left'],
  [/^(open|links?)/i, 'fas fa-arrow-up-right-from-square'],
  [/^(show|view|display)/i, 'fas fa-eye'],
  [/^(sort|order)/i, 'fas fa-arrow-down-wide-short'],
  [/^(move|send)/i, 'fas fa-arrow-right'],
  [/^(filter|loot)/i, 'fas fa-filter']
]

export function headingIcon (heading: string): string | undefined {
  for (const [re, icon] of HEADINGS) if (re.test(heading)) return icon
  return undefined
}
