// What a short text is for, a button or a row's name or a grey line, and what is wrong with it as that.
// The rules in words: handbook/wording.md. Used by `words.test.mjs` and `tools/words.mjs`.
import fs from 'node:fs'
import path from 'node:path'
import { strings } from './words.mjs'

/** Most words each may have. `line`: grey words that always stand under or beside a control: none without a reason. */
export const LIMITS = { heading: 4, button: 4, menu: 5, label: 4, empty: 8, line: 0 }
const SAID = { heading: 'a heading', button: 'a button', menu: 'a menu row', label: 'a name', empty: 'an empty state', line: 'a grey line' }

/** Words Guy refused, and what the game or the trade site calls it. In every text a player reads; `true`: only in what names something. */
export const REFUSED = [
  [/\b(?:un)?tick(?:s|ed|ing)?\b(?! ?(?:rate|damage))/i, '"select", "deselect", "selected"'],
  [/\bbox (?:a?round)\b/i, '"Highlight"', true],
  [/\bchanges? its numbers\b/i, '"Modifies Base Stats"', true],
  [/\b(?:leave|left|leaves) (?:it|them) empty\b/i, '"Empty Socket", or "Empty"'],
  [/\bitem tooltip style\b/i, '"In Game Tooltip Style"'],
  [/\bat (?:its|their) best\b/i, '"high roll"'],
  [/\bevery mod a high roll\b/i, '"perfect roll"'],
  [/\b(?:each|every|one) (?:hit|click|press) (?:does|is|takes|adds)\b/i, 'nothing: leave it out', true],
  [/\b(?:the|mouse) wheel\b/i, '[[Scroll]], which draws the mouse'],
  [/\bspurious\b/i, 'a plain word', true],
  [/\bbuilt?in browser\b/i, '"Built-in Browser"'],
]

const SMALL = /^(?:a|an|the|of|in|on|for|to|and|or|per|with|at|by|from|as|via|vs|×|x|c|div|ex|s|min|h|d|m)$/, UNIT = /^(?:x|c|div|ex|s|min|h|d|m)$/
/** What the word is left as it is: a hole, a key, an address, a site that writes itself small. */
const AS_IS = /\{[^}]*\}|\[\[.*?\]\]|(?:poe|www|poe2?db|poelab|pobb|divicards)(?:\.\p{L}+)?(?:'s)?(?!\p{L})/u
/** A name with the game's capitals: "Move Up", "Loot per Map", "Where It Drops". Guy, 1 January 2027: on every name. */
export function gameCaps (name) {
  return name.replace(new RegExp(`(${AS_IS.source})|(?<![\\p{L}\\p{N}'’./}-])(\\p{Ll}[\\p{L}'’]*)(?![\\p{L}]*\\.\\p{L})(?!\\p{N})`, 'gu'), (all, kept, w, at) => {
    if (kept || w === 'ilvl') return all
    const before = name.slice(0, at), after = name.slice(at + w.length)
    const first = /^[^\p{L}\p{N}{]*$|[:›|]\s$/u.test(before), last = !/[\p{L}\p{N}{]/u.test(after) && !UNIT.test(w)
    const own = w === 'on' && (/\bTurn $/i.test(before) || /^ \/ off/i.test(after)) || w === 'div' && /^ cards/i.test(after)
    return SMALL.test(w) && !first && !last && !own ? w : w[0].toUpperCase() + w.slice(1)
  })
}
/** Says how it is, not what it is called: "Not signed in", "Loading leagues…". */
const STATE = /^(?:No|Not|Nothing|Couldn't|Can't|Loading|Reading|Signing|Waiting|Only|You|You're|This isn't|Similar ones)\b(?! (?:Corrupted|Fractured|Counted|Rated)$)|^(?:\+?\{[^}]*\}\s*)+(?:more|of|·|ago|buyers|selected|is)\b|^\+?\{[^}]*\} ·|^Act \{/

const CALLED = {
  heading: /^(?:head|heads|heading|section_title|caps|group|group_fold|part|tab|Tab::new)$/,
  button: /^(?:seg|\w*button\w*|ghost|undo_word|bevel|choice|segmented\w*|verb|Button::\w+)$/,
  menu: /^(?:item|Item::\w+|menu_\w+|entry|Entry::\w+|Choice::new)$/,
  label: /^(?:col|label|named?|toggle|row|Row::\w+|Col::new|Tile::(?:new|none)|check|chip|field_label|setting|stat|cell|pair|fact|range|start|tier|fractured|who|coin)$/,
  empty: /^(?:empty|empty_with|Row::Words)$/,
  line: /^(?:tells|caption|hint_line|note_line)$/,
}
/** Words that come and go with the mouse, or are said once: a hover, a toast, a question, an error. */
const PASSES = /^(?:tooltip|title|titled|hint|hint_\w+|shown|says?|said|toast|banner|tips?|tip_\w+|help|help_tip|card|ask|info|icon_button|cue|press|go|act|note|notice|notes|Say::\w+|Err|sign|wait|error|fail\w*|refuse|no_match|whole|map_err|value|foot|tick|tick_button|segmented_some|ok_or|ok_or_else|\w*Event::\w+)$/
/** What no player reads: names for the tests, a log, a file, what the game wrote. */
const INSIDE = /^(?:on_\w+|debug_selector|id|placed|spot|word|put|expect|expect_err|context|strip_prefix|strip_suffix|starts_with|ends_with|contains|find|split|split_once|rsplit_once|replace|trim_\w+|get|insert|remove|eq|key|group_hover|family|font_family|picture|image|art|text_width|spaced_width|is_match|from_static|panic!|unreachable!|eprintln!|println!|log!|log|json!|assert\w*!|write!|writeln!|matches!|Regex::new|regex!|re|glyph|icon|namespace_for_type|has_word|sample!|cond!|l!|Regex)$/

/** The code without what is in its strings and comments, as long as before. */
function bare (text) {
  return text.replace(/\/\/[^\n]*|\/\*[\s\S]*?\*\/|r(#+)"[\s\S]*?"\1|r"[^"]*"|b?'(?:\\u\{[0-9a-fA-F]+\}|\\.|[^\\'\n])'|"(?:\\[\s\S]|[^"\\])*"/g, m => m[0] === '/' ? ' '.repeat(m.length) : m[0] === '"' || m[0] === 'r' ? '"' + '_'.repeat(m.length - 2) + '"' : '_'.repeat(m.length))
}
const GREY = /\.text_color\((?:\w+::)*(?:DIM|FAINT|MUTED|QUIET)\)/

/** The strings of a file with the calls around each, the nearest first: `{ line, at, text, in: [{ call, root, arg }], grey }`. */
export function placed (text) {
  text = text.replace(/\r\n/g, '\n')
  const code = bare(text), all = strings(text), out = [], open = [], ended = new Map()
  let next = 0
  for (let i = 0; i < code.length && next < all.length; i++) {
    if (i === all[next].at || (i > all[next].at)) {
      const s = all[next++]
      out.push({ ...s, in: open.filter(o => o.call || o.c === '(').map(o => ({ call: o.call, root: o.root, arg: o.arg, from: o.from, at: o.at })).reverse() })
      if (code[i] === '"') { i = code.indexOf('"', i + 1); if (i < 0) break; continue }
    }
    const c = code[i]
    if (c === '(' || c === '[' || c === '{') {
      const head = code.slice(Math.max(0, i - 80), i), m = c === '{' ? null : head.match(/(\.?)((?:\w+::)*\w+!?)(?:::<[^>]*>)?$/)
      let call = m ? (m[1] || '') + m[2].split('::').slice(-2).join('::').replace(/^[a-z]\w*::/, '') : '', root = call, from = m ? i - m[0].length : i
      if (call && /^(?:if|match|while|for|in|return|else|let|mut|move|Some|Ok|vec!|format!|Into|String::from|SharedString::from|SharedString::new_static|on|Rc::new|Box::new|Arc::new)$/.test(call.replace(/^.*::(?=from$)/, 'String::'))) call = root = ''
      if (m?.[1]) { let b = from - 1; while (/\s/.test(code[b])) b--; const e = ended.get(b); if (e) { root = e.root; from = e.from } else { const w = code.slice(Math.max(0, b - 60), b + 1).match(/[\w.:]+$/); root = w ? w[0] : ''; if (w) from = b + 1 - w[0].length } }
      // A method called as a name of its own says what it is: `self.button("Undo")`.
      if (call[0] === '.' && /^(?:self|this|\w{1,2})$/.test(root)) { call = call.slice(1); root = call }
      open.push({ c, call, root, from, at: i, arg: 0 })
    } else if (c === ')' || c === ']' || c === '}') { const o = open.pop(); if (o) ended.set(i, { root: o.root, from: o.from }) }
    else if (c === ',' && open.length) open.at(-1).arg++
  }
  const first = new Map()
  for (const s of out) if (readable(s.text)) for (const c of s.in) first.set(c.at, Math.min(c.arg, first.get(c.at) ?? 99))
  for (const s of out) {
    for (const c of s.in) { c.later = c.arg > (first.get(c.at) ?? 99); c.signed = /'\\u\{/.test(text.slice(c.at, s.at)) }
    const child = s.in.findIndex(c => c.call === '.child')
    if (child < 0) continue
    const c = s.in[child], after = code.slice(c.at, c.at + 400)
    let deep = 0, end = 0
    for (; end < after.length; end++) { if ('([{'.includes(after[end])) deep++; else if (')]}'.includes(after[end]) && --deep < 0) break; else if (!deep && /[,;]/.test(after[end])) break }
    s.grey = GREY.test(outer(code.slice(c.from, c.at)) + outer(after.slice(0, end)))
  }
  return out
}
/** A chain of calls without what its calls are given, but for a colour. */
function outer (chain) {
  let out = '', deep = 0
  for (const c of chain) { if (c === '(') deep++; if (deep < 2) out += c; if (c === ')') deep-- }
  return out
}

/** What a text is there as. 'passes': it comes and goes. 'inside': nobody reads it. '': can't be told. */
export function kindOf (s) {
  // The mouse is drawn on hovers only, and a question is asked once.
  if (/\[\[|\?$/.test(s.text)) return 'passes'
  for (const c of s.in) {
    // `ink.button(id, its sign, "what it does")`, on a card of the dock.
    if (c.call === '.button' && c.root === 'ink' && c.arg === 2) return 'passes'
    // `(value, "Name", "what it does")`: one of a few, with its hover.
    if (!c.call) { if (c.later) return 'passes'; continue }
    for (const said of [c.call, c.root]) {
      const name = said.replace(/^\./, '')
      if (INSIDE.test(name)) return 'inside'
      if (PASSES.test(name)) return 'passes'
      for (const [kind, is] of Object.entries(CALLED)) if (is.test(name)) {
        // `row("Name", "what it is about", its control)`: the second is a grey line. Everywhere else it is the hover.
        if (c.later) return name === 'row' && c.arg === 1 ? 'line' : 'passes'
        // `chip(id, its sign, how many, "what it does")`: a sign or a name from the data comes first, so this is the hover.
        if (c.signed && (kind === 'button' || name === 'chip') || kind === 'label' && c.arg > 2 && name !== 'row') return 'passes'
        return kind === 'line' && !explains(s.text) ? '' : kind
      }
    }
    if (c.call === '.child') return /^(?:No|Not|Nothing|None) (?:[a-z{]|PoB)/.test(s.text) ? 'empty' : s.grey && explains(s.text) ? 'line' : ''
  }
  return ''
}
/** Words that tell something, not a count or a state. */
const explains = t => words(t.replace(/\{[^}]*\}/g, '')) > 4
const words = t => t.replace(/\{[^}]*\}/g, 'x').split(/\s+/).filter(w => /[\p{L}\p{N}]/u.test(w)).length
/** Something a player could read, not an id, a path, a pattern or a line of a file. */
export const readable = t => /^[\p{Lu}{"“~+]/u.test(t) && /\p{L}{2}/u.test(t) && !/^[A-Z]\w*[A-Z_]\w*$|::|=>|\\[dwsb.]|\(\?|https?:\/\/|[<>]\//.test(t)

/** What is wrong with a text as the kind it is. */
export function wrongName (kind, text) {
  const out = []
  for (const [no, say, names] of REFUSED) if (!names || kind in LIMITS) { const m = text.replace(/\{[^}]*\}/g, 'x').match(no); if (m) out.push(`says "${m[0]}", use ${say}`) }
  if (kind === 'inside') return []
  if (!(kind in LIMITS)) return out
  const n = words(text.replace(/\{[^}]*\}/g, ''))
  if (kind === 'line') out.push('a grey line always on screen: leave it out, or put it on a hover')
  else {
    if (n > LIMITS[kind]) out.push(`${SAID[kind]} of ${n} words, ${LIMITS[kind]} at most`)
    if (/[.!?]\s+\p{Lu}/u.test(text)) out.push(`${SAID[kind]} with a second sentence`)
    else if (kind !== 'empty' && /[^.…]\.$/.test(text)) out.push(`${SAID[kind]} that is a sentence`)
    if (kind !== 'empty' && !STATE.test(text) && !/\n|\\t/.test(text) && gameCaps(text) !== text) out.push(`without the game's capitals: "${gameCaps(text)}"`)
  }
  return out
}
/** Mods in the game's own words, and what only tests read. */
const SKIP = /related\/tables\.rs$|testing|tests?\.rs$|\/bin\/|page_needs\.rs$|client_strings_gen\.rs$/
export const reads = file => /^[^/]+\/src\/.*\.rs$/.test(file) && !SKIP.test(file)
/** The texts of one file a player can read: `{ line, text, kind }`. */
export const texts = code => placed(code).filter(s => readable(s.text)).map(s => ({ line: s.line, text: s.text, kind: kindOf(s), in: s.in }))
/** Every text of the app, with its kind. */
export function everyText (native) {
  const dir = path.join(native, 'crates'), out = []
  for (const f of fs.readdirSync(dir, { recursive: true, withFileTypes: true })) {
    const full = path.join(f.parentPath, f.name), file = path.relative(dir, full).replaceAll('\\', '/')
    if (f.isFile() && reads(file)) out.push(...texts(fs.readFileSync(full, 'utf8')).map(t => ({ file, ...t })))
  }
  return out
}
