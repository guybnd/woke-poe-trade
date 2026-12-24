// The wiki lists stats the game keeps off the item's text, marked "(Hidden)"
// ("Has 6 Augment Sockets (Hidden)"). The marker stays in poe2/uniques.json:
// what builds an item's copy (item-menu-logic.ts, craft/copy-text.ts) leaves
// those lines out by it. Where they're shown to read, the word goes.
const MARK = /\s*\(Hidden\)$/
// Said by the unique's own level already.
const LEVEL = /^Has a Level Requirement of \d+\s*\(Hidden\)$/

/** A unique's lines to read, without the marker. */
export const shownLines = (lines: readonly string[] | undefined): string[] =>
  (lines ?? []).filter(l => !LEVEL.test(l)).map(l => l.replace(MARK, ''))

/** A unique's lines as its copied text has them: no hidden ones. */
export const copiedLines = (lines: readonly string[] | undefined): string[] => (lines ?? []).filter(l => !MARK.test(l))
