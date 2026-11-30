// The next release's notes: release-next-notes.md (notes written before
// release-notes/ existed) and then each pull request's own file in
// release-notes/, in the order they reached master (see release-notes/README.md).
//   node scripts/release-notes.mjs          prints them all
//   node scripts/release-notes.mjs --fold   moves the files' notes into
//                                           release-next-notes.md, deletes the files
import fs from 'fs'
import path from 'path'
import { execFileSync } from 'child_process'
import { fileURLToPath } from 'url'

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const OLD = path.join(root, 'release-next-notes.md')
const DIR = path.join(root, 'release-notes')

// When git first saw the file (its merge to master); files not committed yet last.
function addedAt (file) {
  try {
    const out = execFileSync('git', ['log', '--diff-filter=A', '--format=%ct', '--', path.relative(root, file)], { cwd: root, encoding: 'utf8' }).trim().split('\n').filter(Boolean)
    return out.length ? Number(out[out.length - 1]) : Infinity
  } catch { return Infinity }
}

export function noteFiles (dir = DIR) {
  if (!fs.existsSync(dir)) return []
  // Recursive: a branch named claude/foo writes release-notes/claude/foo.md.
  return fs.readdirSync(dir, { recursive: true })
    .map(f => path.join(dir, String(f)))
    .filter(f => f.endsWith('.md') && path.relative(dir, f).toLowerCase() !== 'readme.md' && fs.statSync(f).isFile())
    .map(f => ({ f, t: addedAt(f) }))
    .sort((a, b) => a.t - b.t || a.f.localeCompare(b.f))
    .map(x => x.f)
}

// A file's notes: its non-empty lines, with a bullet added where one is missing.
export function notesOf (text) {
  return text.split(/\r?\n/).map(l => l.trimEnd()).filter(l => l.trim() && !/^#/.test(l.trim()))
    .map(l => /^\s*[-*] /.test(l) ? l : '- ' + l.trim())
}

const files = noteFiles()
const fresh = files.flatMap(f => notesOf(fs.readFileSync(f, 'utf8')))

if (process.argv.includes('--fold')) {
  let old = fs.readFileSync(OLD, 'utf8')
  if (fresh.length) old = old.replace(/\s*$/, '\n') + fresh.join('\n') + '\n'
  fs.writeFileSync(OLD, old)
  for (const f of files) fs.unlinkSync(f)
  console.log(`Moved ${fresh.length} notes from ${files.length} files into release-next-notes.md.`)
} else {
  const old = notesOf(fs.readFileSync(OLD, 'utf8'))
  console.log([...old, ...fresh].join('\n'))
}
