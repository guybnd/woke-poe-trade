// Turns both games' client_strings.js (the game's own English wording) into
// Rust: node client-strings.mjs
// Simple patterns become plain text matches; the rest keep their source, which
// a unit test compares the hand-written matchers with.
import fs from 'fs'
import path from 'path'
import { fileURLToPath } from 'url'

const here = path.dirname(fileURLToPath(import.meta.url))
const data = path.resolve(here, '../../../renderer/public/data')
const read = async file => {
  // Imported from a data: URL, so Node reads it as a module wherever it sits.
  const code = fs.readFileSync(path.join(data, file))
  return (await import(`data:text/javascript;base64,${code.toString('base64')}`)).default
}
const poe1 = await read('en/client_strings.js')
const poe2 = await read('poe2/en/client_strings.js')

const lit = s => JSON.stringify(s).replace(/\\u([0-9a-f]{4})/g, '\\u{$1}')
const PLAIN = '((?:[^\\\\^$.*+?()[\\]{}|]|\\\\[()$])+?)'
const unescape = s => s.replace(/\\(.)/g, '$1')
function pattern (re) {
  if (re.flags) throw new Error(`Flags: ${re}`)
  let m
  if ((m = new RegExp(`^\\^${PLAIN}\\(\\.\\*\\)\\$$`).exec(re.source))) return `Pattern::After(${lit(unescape(m[1]))})`
  if ((m = new RegExp(`^\\^${PLAIN}\\(\\?<rank>\\.\\+\\)${PLAIN}\\$$`).exec(re.source))) return `Pattern::Between(${lit(unescape(m[1]))}, ${lit(unescape(m[2]))})`
  if ((m = new RegExp(`^\\^\\.\\*${PLAIN}\\$$`).exec(re.source))) return `Pattern::EndsWith(${lit(unescape(m[1]))})`
  return `Pattern::Regex(${lit(re.source)})`
}
const kind = v => typeof v === 'string' ? "&'static str" : Array.isArray(v) ? "&'static [&'static str]" : 'Pattern'
const value = v => typeof v === 'string' ? lit(v) : Array.isArray(v) ? `&[${v.map(lit).join(', ')}]` : pattern(v)

const keys = [...new Set([...Object.keys(poe1), ...Object.keys(poe2)])]
const field = k => k.toLowerCase()
const optional = k => !(k in poe1) || !(k in poe2)
const table = (name, strings) => `pub static ${name}: ClientStrings = ClientStrings {\n${keys.map(k =>
  `    ${field(k)}: ${optional(k) ? (k in strings ? `Some(${value(strings[k])})` : 'None') : value(strings[k])},`).join('\n')}\n};\n`

const out = `//! Made by goldens/client-strings.mjs from renderer/public/data/**/client_strings.js. Don't edit.
use super::client_strings::Pattern;

/// The game's own wording, one table per game (TypeScript's \`TranslationDict\`).
/// A field only one game has is an \`Option\`.
#[derive(Debug)]
pub struct ClientStrings {
${keys.map(k => `    pub ${field(k)}: ${optional(k) ? `Option<${kind(poe1[k] ?? poe2[k])}>` : kind(poe1[k])},`).join('\n')}
}

${table('POE1', poe1)}
${table('POE2', poe2)}`
fs.writeFileSync(path.resolve(here, '../crates/core/src/data/client_strings_gen.rs'), out)
console.log(`${keys.length} strings`)
