// The words a player reads, and what is wrong with them. Used by `words.test.mjs`.
import fs from 'node:fs'
import path from 'node:path'

/** Most words one text may have. A longer one is several texts, or says what the player sees already. */
export const MOST = 25
/** Our own words for the app's insides, and filler. */
export const BANNED = [
  /\bin our data\b/i, /\bplain rules\b/i, /\breference filter\b/i, /\bbias over\b/i, /\bwithout any delay\b/i, /\bpolling\b/i, /\bunder the hood\b/i,
  // The mouse is drawn, not written: `[[Scroll]] to change`.
  /\bthe wheel\b/i, /(?<!\[)\b(?:Click|Press|Right-click|Double-click|Scroll|Drag) (?:to|for)\b/, /(?<!\[)\b(?:Click|Right-click|Scroll|Drag):/, /\bUndo for a moment\b/i, /\bYou can undo\b/i,
  /\bsimply\b/i, /\bseamless/i, /\bleverag/i, /\bnote that\b/i, /\bplease note\b/i, /\brest the mouse\b/i, /\bthe rest\) (is|are)\b/i, /\s\u2014\s/,
]

/** The strings of a Rust file with the line each starts on: no comments, no tests. */
export function strings(text) {
  text = text.replace(/\r\n/g, '\n').split(/^#\[cfg\((?:all\()?test\b.*\]\s*\n(?:.*\n)?(?:pub(?:\([a-z]+\))? )?mod \w+ \{/m)[0]
  const out = []
  let line = 1
  const all = /\n|\/\/[^\n]*|\/\*[\s\S]*?\*\/|r(#+)"([\s\S]*?)"\1|r"([^"]*)"|b?'(?:\\u\{[0-9a-fA-F]+\}|\\.|[^\\'\n])'|"((?:\\[\s\S]|[^"\\])*)"/g
  for (const m of text.matchAll(all)) {
    const raw = m[2] ?? m[3] ?? m[4]
    if (raw !== undefined) out.push({ line, at: m.index, text: raw.replace(/\\\n\s*/g, '').replace(/\\n/g, '\n').replace(/\\"/g, '"').replace(/\\u\{([0-9a-fA-F]+)\}/g, (_, h) => String.fromCodePoint(parseInt(h, 16))) })
    line += m[0].split('\n').length - 1
  }
  return out
}
/** Prose: words with spaces between them, not a pattern, a path, a log line or a list of names. */
export function prose(text) {
  const words = text.split(/\s+/).filter(w => /[a-z]/i.test(w))
  return words.length >= 6 && /^[A-Z~{"“.*(\s-]/.test(text) && /\b(a|an|the|it|its|is|are|to|of|in|for|your|you|and|or)\b/.test(text) && !/\\[dwsb.]|\(\?|=>|::|<\/|https?:\/\/\S+$|^\s*(SELECT|INSERT|CREATE)\b/.test(text)
}
/** What is wrong with one text: nothing for a good one. A list is judged a line at a time. */
export function wrong(text) {
  const out = []
  const longest = Math.max(...text.split('\n').map(l => l.replace(/\{[^}]*\}/g, 'x').split(/\s+/).filter(w => /[\p{L}\p{N}]/u.test(w)).length))
  if (longest > MOST) out.push(`${longest} words in one go, ${MOST} at most`)
  if (text.split('\n').some(l => (l.match(/;\s/g) ?? []).length > 1)) out.push('a chain of semicolons')
  for (const b of BANNED) { const m = text.match(b); if (m) out.push(`says "${m[0].trim()}"`) }
  return out
}
/** Words that always stand under a setting's name. What explains goes in `.hint`, behind the "?". */
export function captions(text) {
  return [...text.replace(/\r\n/g, '\n').matchAll(/\.shown\((?:move )?\|_\| "((?:\\.|[^"\\])*)"\.into\(\)\)/g)].map(m => m[1]).filter(t => t.split(/\s+/).length > 3)
}
/** Every text of the app that breaks a rule: `{ file, line, text, why }`. */
export function found(native) {
  const out = [], read = { files: 0, texts: 0 }
  const dir = path.join(native, 'crates')
  for (const f of fs.readdirSync(dir, { recursive: true, withFileTypes: true })) {
    const full = path.join(f.parentPath, f.name), file = path.relative(dir, full).replaceAll('\\', '/')
    if (!f.isFile() || !/^[^/]+\/src\/.*\.rs$/.test(file) || /testing|tests?\.rs$|\/bin\/|page_needs\.rs$|client_strings_gen\.rs$/.test(file)) continue
    const text = fs.readFileSync(full, 'utf8')
    read.files++
    for (const s of strings(text)) if (prose(s.text)) { read.texts++; const why = wrong(s.text); if (why.length) out.push({ file, line: s.line, text: s.text, why: why.join(', ') }) }
    if (file.startsWith('settings-window/')) for (const t of captions(text)) out.push({ file, line: 0, text: t, why: 'always stands under a setting: put it in .hint' })
  }
  return { out, read }
}
