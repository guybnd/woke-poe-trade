// Parses the game's stat description files (data/statdescriptions/*.csd in
// PoE 2, Metadata/StatDescriptions/*.csd in PoE 1) into the shape RePoE's
// stat_translations.json has, so the mod text code reads either:
//   [{ ids: ['base_maximum_life'], English: [{ condition: [{}], format: ['+#'],
//      index_handlers: [[]], string: '{0} to maximum Life' }] }]
//
// The file, English part only:
//   description [name]
//   	1 base_maximum_life            <- how many stats, then their ids
//   	1                              <- how many wordings
//   		# "{0:+d} to maximum Life"   <- a condition per stat, the text, handlers
//   	lang "French"                  <- other languages follow; skipped
// Conditions: "#" any value, "5" exactly 5, "1|#" 1 or more, "#|-1" -1 or
// less, "!0" anything but 0. Handlers after the text name a stat by its
// 1-based number: "negate 1", "per_minute_to_per_second 2".

// The game's files have the odd typo ("1|99#"): a stray '#' after a number is ignored.
const COND = /^(!?)(#|-?\d+)#?(?:\|(#|-?\d+)#?)?$/

function condition (token) {
  const m = COND.exec(token)
  if (!m) throw new Error(`stat descriptions: bad condition "${token}"`)
  const [, not, a, b] = m
  if (not) return { negated: true, min: Number(a), max: Number(a) }
  if (b == null) return a === '#' ? {} : { min: Number(a), max: Number(a) }
  return { ...(a === '#' ? {} : { min: Number(a) }), ...(b === '#' ? {} : { max: Number(b) }) }
}

// '{0:+d}' -> format '+#', '{0}' / '{0:d}' -> '#'; the string keeps '{0}'.
function wording (text, count) {
  const format = Array(count).fill('ignore')
  // "{}" is the next stat in order; "\n" in the file is a line break.
  let next = 0
  const string = text.replace(/\\n/g, '\n').replace(/\{(\d*)(?::([^}]*))?\}/g, (_, n, spec) => {
    const i = n === '' ? next : Number(n)
    next = i + 1
    format[i] = spec && spec.includes('+') ? '+#' : '#'
    return `{${i}}`
  })
  return { string, format }
}

function handlers (rest, count) {
  const out = Array.from({ length: count }, () => [])
  const words = rest.trim().split(/\s+/).filter(Boolean)
  for (let i = 0; i < words.length; i++) {
    const name = words[i]
    // "reminderstring ReminderTextX" and similar take a word, not a stat number.
    if (name === 'reminderstring' || name === 'markup') { i++; continue }
    // A bare number is a stray stat number, not a handler.
    if (/^\d+$/.test(name)) continue
    const n = Number(words[i + 1])
    if (Number.isInteger(n) && n >= 1 && n <= count) { out[n - 1].push(name); i++ }
    // "canonical_line" and other flags without a stat: nothing to apply.
  }
  return out
}

/** @param {string} text the whole file @returns {Array<{ ids: string[], English: object[] }>} */
export function parseStatDescriptions (text) {
  const lines = text.split(/\r?\n/)
  const out = []
  const hidden = new Set()
  for (let i = 0; i < lines.length; i++) {
    // "no_description <id>": the file shows no line for that stat, even one
    // a file it includes words.
    const nd = /^no_description\s+(\S+)/.exec(lines[i].trim())
    if (nd) { hidden.add(nd[1]); continue }
    if (!/^description\b/.test(lines[i].trim())) continue
    const head = lines[++i]?.trim().split(/\s+/) ?? []
    const count = Number(head[0])
    const ids = head.slice(1, 1 + count)
    if (!count || ids.length !== count) continue
    const n = Number(lines[++i]?.trim())
    const English = []
    for (let k = 0; k < n; k++) {
      const line = lines[++i]?.trim() ?? ''
      // conditions, then the quoted text, then handlers.
      const q1 = line.indexOf('"')
      const q2 = line.lastIndexOf('"')
      if (q1 < 0 || q2 <= q1) continue
      // "gem_quality" after the conditions: a wording only a gem's quality line uses.
      const words = line.slice(0, q1).trim().split(/\s+/)
      // "table_only" (PoE 2): a short "Label@value" wording for a skill's stat table, not its tooltip.
      const conds = words.filter(w => w !== 'gem_quality' && w !== 'table_only').slice(0, count).map(condition)
      const { string, format } = wording(line.slice(q1 + 1, q2), count)
      English.push({ condition: conds, format, index_handlers: handlers(line.slice(q2 + 1), count), string, ...(words.includes('gem_quality') ? { gem_quality: true } : {}), ...(words.includes('table_only') ? { table_only: true } : {}) })
    }
    if (English.length) out.push({ ids, English })
  }
  // The file describes some stats twice ("Your Offerings have {0}% increased
  // Effect", later "{0}% increased effect of Offerings"): the game uses the
  // later one, as the trade site's wording shows. Keep it, in its place.
  const last = new Map(out.map((t, i) => [t.ids.join(','), i]))
  const kept = out.filter((t, i) => last.get(t.ids.join(',')) === i)
  // Not an entry, so the mod builds' JSON never shows it.
  Object.defineProperty(kept, 'hidden', { value: hidden })
  return kept
}
