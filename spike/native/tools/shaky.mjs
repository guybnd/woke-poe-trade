// Tests that failed in a check and passed when they were run again alone. They hold up nobody, and must not be forgotten: the
// join names them in its last lines, and the devbox keeps a list, native-shaky.txt in its work folder.
//   node tools/shaky.mjs     the list: how often each, where, and when last. Take a line out once its test is repaired:
//   node tools/shaky.mjs --repaired <part of its name>
import fs from 'node:fs'
import path from 'node:path'
import { spawnSync } from 'node:child_process'
import { pathToFileURL } from 'node:url'
import { devbox, reach } from './devbox.mjs'

/** How a check says it, so that whoever started it on another machine hears it too. */
export const SAYS = 'SHAKY '
export const said = text => text.split('\n').filter(l => l.includes(SAYS)).map(l => l.slice(l.indexOf(SAYS) + SAYS.length).trim())

const there = (box, line, input) => { const [program, args] = box.host ? ['ssh', [...reach(box), box.host, line]] : ['bash', ['-c', line]]; const r = spawnSync(program, args, { input, encoding: 'utf8', windowsHide: true }); return r.status ? null : r.stdout }
const list = box => `${box.work}/native-shaky.txt`
/** Into the list. On the devbox the check writes it straight there (devbox.sh). `where`: which machine it was on. */
export function keep (cwd, names, where, { file = process.env.WOKE_SHAKY, box = file ? null : devbox(cwd), at = new Date() } = {}) {
  const text = names.map(n => `${at.toISOString().slice(0, 16)}Z\t${where}\t${n}\n`).join('')
  if (text && file) fs.appendFileSync(file, text); else if (text && box) there(box, `cat >> ${list(box)}`, text)
}
/** The most often first. */
export function table (text) {
  const by = new Map()
  for (const [at, where, name] of text.split('\n').map(l => l.split('\t')).filter(l => l[2])) { const o = by.get(name) ?? { n: 0, where: new Set(), last: '' }; by.set(name, { n: o.n + 1, where: o.where.add(where), last: at > o.last ? at : o.last }) }
  return [...by].sort((a, b) => b[1].n - a[1].n).map(([name, o]) => `${String(o.n).padStart(3)} x  ${name}  (${[...o.where].join(', ')}, last ${o.last.replace('T', ' ')})`)
}

if (process.argv[1] && import.meta.url === pathToFileURL(path.resolve(process.argv[1])).href) {
  const box = devbox(process.cwd()), text = box && there(box, `cat ${list(box)} 2> /dev/null || true`), done = process.argv[2] === '--repaired' ? process.argv[3] : ''
  if (text === null) { console.log('The devbox, which has the list, doesn\'t answer.'); process.exitCode = 3 } else if (done) {
    const gone = text.split('\n').filter(l => l.split('\t')[2]?.includes(done)), left = text.split('\n').filter(l => l && !gone.includes(l))
    if (there(box, `cat > ${list(box)}`, left.map(l => l + '\n').join('')) === null) process.exitCode = 3
    console.log(`Taken out: ${[...new Set(gone.map(l => l.split('\t')[2]))].join(', ') || 'nothing has that in its name'}`)
  } else console.log(table(text).join('\n') || 'None.')
}
