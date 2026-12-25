// A made-up app for `overlay-key-changed` of parts/play-keys.mjs. `how` has it do one thing wrong.
import fs from 'node:fs'
import path from 'node:path'

export default ({ how, where, gets, say }) => {
  const key = JSON.parse(fs.readFileSync(path.join(process.env.WOKE_NATIVE_KEPT, 'apt-data/config.json'), 'utf8')).overlayKey.replaceAll(' ', '')
  let front = true, search = false
  const own = key === 'Home' && how !== 'takes-home'
  if (key === 'Home' && how !== 'silent') say(`hotkey ${key} is the game's own, so it stays off`)
  const draw = () => where(search ? { 'search-box': [100, 100, 400, 40] } : {})
  setTimeout(draw, 50)
  return {
    // Not drive.mjs's Shift + Space: this app has the key of its settings.
    overlay: true,
    get front () { return front },
    heard (what, rest) {
      if (what !== 'key') return
      if (rest === key && !own) {
        if (front ? how === 'never-opens' : how === 'never-shuts' || how === 'types' && search) return
        front = !front; search = false
        if (how === 'leaks') gets(key.split('+').at(-1))
      } else if (rest === 'Ctrl+Space') { front = false; search = true } else if (rest === 'Escape') { front = true; search = false } else if (front) gets(rest)
      setImmediate(draw)
    },
    picture: () => [10, 10, 10]
  }
}
