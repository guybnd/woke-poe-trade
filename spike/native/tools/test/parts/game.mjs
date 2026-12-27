// What a press or a click makes the game do, played by examples/acts.rs: it has the
// stand-in game and says PASS or FAIL for each thing it tried.
import fs from 'node:fs'
import path from 'node:path'
import { NotReached, checked } from '../runner.mjs'

const ITEMS = { 1: ['items', /^beast-.*\.txt$/], 2: ['poe2', /^(AnointedAmuletAdvanced|ArmourHighValueRareItem|BowThreeAugments)\.txt$/] }

const open = (...first) => async ctx => {
  const kept = ctx.folder(ctx.name), items = path.join(kept, 'items'), title = `Woke test ${ctx.game}`
  fs.mkdirSync(items)
  const [dir, which] = ITEMS[ctx.game], from = path.join(ctx.repo, 'testing/fixtures', dir)
  for (const f of fs.readdirSync(from)) if (which.test(f)) fs.copyFileSync(path.join(from, f), path.join(items, f))
  // acts writes the settings itself, in a folder for each game below this one.
  const s = ctx.start({
    run: 'game', kept, program: ctx.tool('examples/acts'),
    app: ['--log', '--offline', '--title', title, '--rig', '--key', 'item-check.hotkey=Alt + I'],
    args: app => ['--serve', ...first, title, items, '--', ...app]
  })
  ctx.opened(s)
  const said = await s.until(l => (l === null || l === '## ready' || l.startsWith('## in use') ? l ?? 'it ended' : undefined))
  if (said !== '## ready') throw new Error(`the stand-in game never got ready: ${said}`)
  return s
}
const run = id => async (s, finds) => {
  const end = s.until(l => {
    if (l === null) return 'the test program ended'
    if (l.startsWith(`## end ${id} `)) return l.slice(8 + id.length)
    if (l.startsWith('UNPROVEN ')) finds.unproven(l.slice(9))
    checked(l, finds)
  })
  s.send(`part ${id}`)
  const how = await end
  if (how === 'unknown') throw new NotReached(`acts doesn't know ${id}: it's from another build`)
  if (how === 'the test program ended') finds.check(how, false)
  return how
}
const part = (id, limit, shows, not, covers = []) => ({ id, covers, limit: limit * 1000, proves: { shows, not }, run: run(id) })

export default [{
  name: 'game', start: 120000, open: open(), parts: [
    part('dock-places', 90, 'Clicks on the places of the dock while the game is in front, a text box there, clicks beside them, and a hung overlay.', "The places are made up by the test: the real icons and cards aren't tried."),
    part('dock-mouse', 60, 'Hover, pointer, right click, wheel and drags on those places.', "The real icons and cards aren't tried."),
    part('dock-lines', 60, 'A click there that types a chat line, also with no program in front.'),
    part('alt-see-through', 40, 'Holding Alt hides everything of ours, and it comes back; no key stays down.'),
    part('game-typing', 90, "F5 and a page's stash search type once, with the clipboard put back, and never into another program.", 'What the real game does with the keys.'),
    part('game-lines', 80, 'Different lines close together all go out in order, ten chat lines too, a double click is one, and what comes too late or with another program in front is told and never typed.', "What the real game does with the keys. The lines are asked for the way a tool's page asks, not by a page.", ['chat-lines']),
    part('item-keys', 40, 'A key for the hovered item copies it once; with no item the clipboard stays.', 'That the tool then opens with the item.'),
    part('item-keys-late', 240, 'With a game that looks at the keys 0, 16, 50 and 120 ms after the C: Alt + F, Alt + Q, keys with Ctrl or Shift beside Alt, and Ctrl + D each copy once with Alt up and Ctrl down. Alt held, let go early or late, F held or pressed twice, another program meanwhile: no plain key, click or stuck key.', 'When the real game looks at them.'),
    part('refused-front', 120, 'With the overlay refused the front: the hotkeys and typed lines still reach the game, its key shuts it, and in another program it is gone and the hotkeys are off. A check opened so leaves the game its keys but Escape, which shuts it; a click gives it the keyboard, and the check key and the overlay key work.', "Windows' own refusal: the app is told to act as if."),
    part('refused-by-windows', 60, 'Windows itself refuses the overlay the front: it is open over the game, the check key and its own key work, and in another program it is gone and no hotkey works.', 'Where Windows lets it through all the same this is UNPROVEN.', ['overlay-on-the-game/refused']),
    part('hung-open', 90, "With the overlay open and its thread stopped, the rescue key gives the game the front back, and clicks and a chat key are the game's while it hangs; once it answers it is shut, and its key opens it again.", 'The overlay is stopped on purpose, by the test.', ['overlay-on-the-game/hung']),
    part('hung-check', 75, 'The same with the check key pressed twice during the hang: it copies, the game keeps the front, the clicks and the keys, and nothing of it opens later.', 'The overlay is stopped on purpose, by the test.'),
    part('hung-alone', 75, 'With the overlay open, or the mouse on the dock, and its thread stopped the app gives the game the front, the clicks and the keys by itself, with no key pressed; a step of 0.7 s is no hang. The dock comes back by itself.', 'The overlay is stopped on purpose, by the test.'),
    part('hung-item', 75, 'The overlay answers the check key and then hangs on the item: with the rescue key and without, the game has its front, clicks and keys back, and nothing opens when the item is done at last.', 'The overlay is stopped on purpose, by the test.'),
    part('hung-play', 120, "The app's thread stops during play: the check key and the overlay's key leave the game its front, clicks and keys, and nothing opens later, nor over another program. One stuck for 0.3 s opens the check all the same, and with or without the keyboard a click, Escape, the check key and the overlay's key do with it what they should.", 'The overlay is stopped on purpose, by the test.'),
    part('hung-game', 90, 'The game hangs while the overlay is asked for: the keys pressed next are heard. A program that only promised what it copied hangs: the check key copies the item, a chat key types, and both work once it answers. How long a copy of the stand-in itself waits then, and who has the clipboard open, is in the results.', 'Where another program holds the clipboard meanwhile this is UNPROVEN, with its name.', ['overlay-on-the-game/hung-game']),
    part('quick-tap', 150, 'A tap of 40 ms on Ctrl + D and Alt + I with a game that copies 30, 60 and 120 ms later: one copy, and the check has the keyboard each time.', 'How long the real game takes to copy.'),
    part('nothing-to-show', 120, "The wiki key on an item that can't be read, however Windows lets the overlay in: it stays shut and the next key is the game's. The check key right after opens its check.", 'That its note is seen: notes-with-no-item has that.'),
    // About 215 s. In the run of 27 Dec 02:21 the steps before took 41 s, "D again as the copy ends" about 40 s for each of
    // its three ways, and what comes after that is 50 s more. Every wait and limit inside is as it was.
    part('check-key-twice', 290, 'Ctrl held and D pressed twice, 20, 80 and 400 ms apart, with a game that copies after 15 and 60 ms, on one item, on two, and with a check pinned: one check, no plain D in the game, nothing typed, the clipboard put back.', 'How long the real game takes to copy.'),
    part('held-as-it-opens', 150, 'W, Shift or the right mouse button held as a check opens, or W tapped just before: it ends the same whether Windows gave the overlay the front the ordinary way or joined to the game. Nothing stuck, nothing pressed twice. A game that stops right then holds nobody.', 'The real game, and its own fullscreen mode.'),
    part('fast-keys', 205, "Escape and the overlay's own key, 20, 40 and 80 ms from one press to the next, and both while the app's thread is busy: every press opens or shuts, the game or the overlay has the front as it should, and no key is stuck. The key held for a second opens it once.", "What the game does with an Escape that comes before the overlay is in front: it's the game's too."),
    part('same-name', 60, "Two windows of one name: the hotkeys and the overlay go with the one whose program is the game's by its name, and never with the other.", "The windows have the test's title, not the game's: with that one the app also passes over the folder at the start, which is only in its unit tests.", ['overlay-on-the-game/same-name']),
    part('other-program', 70, 'Nothing opens or stays over another program, which gets its clicks, also when the player leaves during a copy; "Log keys" hears its keys only while on; a second window of the game takes over.', undefined, ['overlay-on-the-game/other-program']),
    part('back-to-theirs', 150, "Settings picked in the menu by the clock over another program: shutting the overlay by any key, or its own hang, brings that program back and not the game, also with the dock drawn; one minimised or hidden meanwhile, and nothing is brought up; the player gone on to a second one, and that stays.", "The menu by the clock itself: a window of the kind the taskbar has stands in for it, and the pick is told to the app. A program really closed counts as a hidden one."),
    part('front-switching', 420, "Some 170 times back and forth between the game and another program, slow and as fast as it goes, from five states: nothing of ours stays over the other program, and all of it is there in the game."),
    part('front-switching-deaf', 420, "The same with the app told nothing by Windows of who is in front: its own look puts it right within half a second."),
    part('front-switching-half', 420, "The same with half of what Windows tells lost."),
    part('front-switching-odd', 420, "The same around a screen snip, a hotkey another program had, a game that is minimised, hangs, or is closed and started again.", "The snip's keys themselves: the app is told they were pressed, and a program with a snipping tool's name stands in for one."),
    part('hide-and-back', 60, "Hide all, its note, and the mouse's Back beside everything.", 'Back beside the small poe.ninja card.')
  ]
}, {
  name: 'no-files', games: [2], start: 120000, open: open('--no-files'), parts: [
    part('toolkit-no-files', 120, "With the game's log and settings file missing, the Toolkit icon shows.", 'That it looks right: something is drawn where the icons go. See toolkit-*.png in files/no-files-....')
  ]
}]
