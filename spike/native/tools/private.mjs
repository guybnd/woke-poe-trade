// Does a built file say who built it, or where? The repository is public, and a deleted branch can still be fetched for a
// while. A compiler puts its folders into what it makes, an archive the owner of its files. Every byte is looked at before
// each push (built.mjs), also as Windows' two-byte text.
import os from 'node:os'
import path from 'node:path'
import { execFileSync } from 'node:child_process'

const said = (cwd, ...a) => { try { return execFileSync('git', a, { cwd, encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] }).trim() } catch { return '' } }
/** Who and what this machine and the devbox are. `box`: devbox.json, which isn't in the repository; its `private` names more words. */
export function here (cwd, box) {
  const [user, address] = box?.host?.split('@') ?? []
  return {
    users: [os.userInfo().username, path.basename(os.homedir()), user],
    words: [os.hostname(), said(cwd, 'config', 'user.email'), ...(box?.private ?? [])],
    addresses: [address, ...Object.values(os.networkInterfaces()).flat().filter(i => !i.internal && i.family === 'IPv4').map(i => i.address)]
  }
}
const lower = b => { const c = Buffer.from(b); for (let i = 0; i < c.length; i++) if (c[i] > 64 && c[i] < 91) c[i] += 32; return c }
const KEYS = [['ghp_', /^\w{30}/], ['gho_', /^\w{30}/], ['ghs_', /^\w{30}/], ['github_pat_', /^\w{30}/], ['AKIA', /^[A-Z0-9]{16}/], ['sk-ant-', /^[\w-]{20}/], ['PRIVATE KEY-----', /^[\s\\nr]*[A-Za-z0-9+/=]{40}/]]

/** Home folders that are nobody's here: where the makers of the compiler built it, and one that a test makes up. */
const NOBODYS = ['runner', 'me']
/** What of it is in these bytes, in words; empty when nothing is. */
export function traces (bytes, { users = [], words = [], addresses = [] }) {
  const small = lower(bytes), found = new Set(), clean = l => [...new Set(l.filter(Boolean).map(w => w.toLowerCase()))]
  // Every place of a word, and what stands before and after it.
  const each = (word, f, all = small) => {
    for (const code of ['latin1', 'utf16le']) {
      const w = Buffer.from(word, code), step = code === 'latin1' ? 1 : 2
      const text = (from, to) => all.subarray(Math.max(0, from), to).toString(code)
      for (let i = all.indexOf(w); i >= 0; i = all.indexOf(w, i + 1)) f(text(i + w.length, i + w.length + 80 * step), text(i - step, i))
    }
  }
  // A short name is in many a word: only where it is a folder, an account or the owner in an archive.
  for (const u of clean(users)) {
    for (const w of [`/${u}`, `\\${u}`]) each(w, after => { if (!/^[\w.-]/.test(after)) found.add('a user\'s folder') })
    each(`${u}@`, (after, before) => { if (!/\w/.test(before)) found.add('a user\'s account') })
    each(`\0${u}\0`, () => found.add('a user\'s name'))
    if (u.length > 4) each(u, () => found.add('a user\'s name'))
  }
  each('/home/', (after, before) => { const who = !/[\w.]/.test(before) && after.match(/^[a-z][\w-]*(?=\/)/)?.[0]; if (who && !NOBODYS.includes(who)) found.add('a home folder') })
  for (const w of clean(words)) if (w.length > 3) each(w, () => found.add('a private word'))
  for (const a of clean(addresses)) each(a, (after, before) => { if (!/^\d/.test(after) && !/[\d.]/.test(before)) found.add('an address') })
  // In the middle of a word only when what follows is all letters and digits: the compiler's own names have "fights_" in them, and _ all over.
  for (const [start, rest] of KEYS) each(start, (after, before) => { if (rest.test(after) && (!/\w/.test(before) || /^[^\W_]{20}/.test(after))) found.add('a key') }, bytes)
  return [...found]
}
