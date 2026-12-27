// Which lines of the app the parts wait for, and which ones the app prints: for source.test.mjs.
import fs from 'node:fs'
import path from 'node:path'

const noComments = text => text.replace(/^\s*(\/\/|\*|\/\*).*$/gm, '')
/** What is surely in it: a template up to its first hole, a regex up to its first sign. */
const sure = (text, regex) => (regex ? text.replace(/\\([^\w])/g, '\u0001$1').split(/(?<!\u0001)[[\](){}.*+?|^$\\]/)[0].replace(/\u0001/g, '') : text.split('${')[0])

/** `[{ file, line }]`: each line of the app that a part looks for, as far as its words are fixed. */
export function waited (files) {
  const out = []
  for (const [file, whole] of Object.entries(files)) {
    const text = noComments(whole), add = line => { if (line.trim()) out.push({ file, line }) }
    for (const [, , said, name] of text.matchAll(/\.said\((?:(['"`])(.+?)\1|([A-Z_]+)\))/g)) add(sure(said ?? new RegExp(`\\b${name} = (['"\`])(.+?)\\1`).exec(text)?.[2] ?? `?${name}`))
    // The log itself: each of its lines has "app: " in front.
    for (const [, , said] of text.matchAll(/(['"`])(?: {2})?app: ([^'"`]+)\1/g)) add(sure(said))
    for (const [, said] of text.matchAll(/\/app: ((?:\\.|[^/\\\n])+)\/[a-z]*\.(?:test|exec)\(/g)) add(sure(said, true))
  }
  return out
}

const NOTED = String.raw`faults::note|(?<!places::)\bsay|\b[Ll]og|\btell`, PRINTED = String.raw`println!|places::say|\bsay_note`
const WORDS = String.raw`\(\s*(?:\|\|\s*)?(?:&\s*)?(?:format!\(\s*)?"((?:[^"\\]|\\.)*)"`
const words = (text, by) => [...text.matchAll(new RegExp(`(?:${by})${WORDS}`, 'g'))].map(m => m[1].replace(/\\(.)/g, '$1'))
/**
 * What the app says, by how it says it: `noted` goes to its log and by that to the console, `printed`
 * to the console alone, `kept` never there (a key's line has a print of its own).
 */
export function says (sources) {
  const text = noComments(sources.join('\n'))
  const tagged = [...text.matchAll(new RegExp(String.raw`log(?:\(\))?\.write${WORDS}`, 'g'))].map(m => m[1]), own = /^(?:info|warn|error) \[app\] /
  // Made first, and noted in one of the next lines.
  const made = [...text.matchAll(/let (\w+) = format!\("((?:[^"\\]|\\.)*)"(?=((?:.*\n){5}))/g)].filter(m => new RegExp(String.raw`\bnote\(&${m[1]}\)`).test(m[3])).map(m => m[2])
  return {
    noted: [...words(text, NOTED), ...made, ...tagged.filter(l => own.test(l)).map(l => l.replace(/^info \[app\] /, ''))],
    printed: words(text, PRINTED),
    kept: [...tagged.filter(l => !own.test(l)), ...words(text, String.raw`log(?:\(\))?\.(?:key|show)`)]
  }
}
/** How much of a line the app's words surely make, from its start: 0 when they can't be it. A hole of theirs is anything. */
export function fits (said, line) {
  // At its start rather than behind other words.
  if (said.includes(line)) return line.length + (said.startsWith(line) ? 0.5 : 0)
  const parts = said.split(/\{[^{}]*\}/)
  return parts.length > 1 && parts[0].trim() && line.startsWith(parts[0]) ? parts[0].length : 0
}
/** The ways of `says` that make a line best. */
export function ways (all, line) {
  const best = Object.entries(all).map(([way, list]) => [way, Math.max(0, ...list.map(l => fits(l, line)))]), most = Math.max(...best.map(b => b[1]))
  return most ? best.filter(b => b[1] === most).map(b => b[0]) : []
}
const NOTES = /\bnote\(/
/** The lines printed beside a note of the same words: they would come twice. */
export function doubled (source) {
  const rows = noComments(source).split('\n')
  return rows.filter((row, i) => {
    const what = /(?<!e)println!\("\{(\w+)(?::[^}]*)?\}"\)|(?<!e)println!\("\{\}", &?(\w+)\)/.exec(row), name = what?.[1] ?? what?.[2]
    if (!name) return false
    const near = rows.slice(Math.max(0, i - 4), i + 5).map((r, k) => [Math.abs(k - Math.min(i, 4)), r]).filter(([d, r]) => (d || NOTES.test(r)) && new RegExp(String.raw`(?:\w+|\))\(&?(?:format!\("[^"]*\{)?${name}\b`).test(r)).sort((a, b) => a[0] - b[0])
    return near.length > 0 && new RegExp(String.raw`(?:\bnote|\bsay|\b[Ll]og|\.write)\(&?(?:format!\("[^"]*\{)?${name}\b`).test(near[0][1])
  }).map(r => r.trim())
}
