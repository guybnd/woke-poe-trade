// The editor's own logic, on the site's real content: the files it writes read
// back the same, edits survive a site that changed meanwhile, and every kind of
// change can be undone. check-phone.mjs runs it; alone: node docs/scripts/editor/check.mjs
import { pathToFileURL } from 'node:url'
import { featuresFile, readSite } from './files.mjs'
import { changesOf, contentOf, copy, editsOf, placeOf, putBack, remove, same, withEdits } from './model.js'

const load = (src) => import(`data:text/javascript,${encodeURIComponent(src)}`)
const total = (c) => c.tree.flatMap(h => h.subs.flatMap(s => s.ids)).length

export async function checkEditor () {
  const failures = []
  const want = (ok, msg) => { if (!ok) failures.push(`editor: ${msg}`) }
  const site = await readSite()
  const live = contentOf(site)
  const written = async (c) => { const m = await load(featuresFile(c)); return { ...contentOf({ ...m, page: site.page }), headlinesOf: m.headlinesOf } }
  const lists = ({ h, f, tree }) => ({ h, f: Object.fromEntries(tree.flatMap(x => x.subs.flatMap(s => s.ids)).map(id => [id, f[id]])), tree })
  want(same(lists(await written(live)), lists(live)), 'the site\'s own content does not come back the same')
  want(!changesOf(live, live).length && !Object.keys(editsOf(live, live)).length, 'an untouched site shows changes')

  // One of each: a text for one game, off in one game, a move, a delete.
  const [first, second] = live.tree
  const [a, b, c] = first.subs[0].ids
  const now = copy(live)
  now.f[a].text = { poe1: 'It\'s \\ new', poe2: now.f[a].text.poe2 ?? now.f[a].text.both }
  now.f[b].off = ['poe1']
  second.subs[0].ids.length && now.tree[1].subs[0].ids.unshift(remove(now.tree, 'f', c))
  const gone = first.subs[1].ids[0]
  remove(now.tree, 'f', gone)
  const out = await written(now)
  want(same(lists(out), lists(now)), 'edited content does not come back the same')
  const shown = out.headlinesOf('poe1').flatMap(h => h.subs.flatMap(s => s.features))
  want(!shown.some(f => f.id === b || f.id === gone), 'a feature that is off or deleted still shows')
  want(shown.find(f => f.id === a)?.text === 'It\'s \\ new', 'a changed text does not show')
  const types = changesOf(live, now).map(x => x.type).sort().join()
  want(types === 'deleted,moved,off,text', `four changes are listed as ${types}`)
  const edits = editsOf(live, now)
  want(same(withEdits(live, edits).content.tree, now.tree), 'saved edits load differently')

  // The site changes meanwhile: a new feature, a deleted one, a text Guy left alone.
  const newer = copy(live)
  newer.f.fresh = { name: { both: 'Fresh' }, text: { both: 'New here' }, off: [] }
  newer.tree[0].subs[0].ids.splice(1, 0, 'fresh')
  const dropped = second.subs[0].ids[1]
  remove(newer.tree, 'f', dropped)
  newer.f[b].text = { both: 'Newer text' }
  newer.f[a].text = { both: 'Changed there too' }
  const merged = withEdits(newer, edits)
  want(placeOf(merged.content.tree, 'fresh')?.i === 1, 'a feature the site gained is lost')
  want(!placeOf(merged.content.tree, dropped) && !placeOf(merged.content.tree, gone), 'a deleted feature is back')
  want(merged.content.f[b].text.both === 'Newer text', 'an old text came back over a newer one')
  want(same(merged.clashes, [`f.${a}.text`]), `clashes are ${merged.clashes}`)
  want(total(merged.content) === total(newer) - 1, 'features went missing or doubled in the merge')

  // A deleted headline comes back whole, in its place.
  const cut = copy(live)
  remove(cut.tree, 'h', second.id)
  want(changesOf(live, cut).length === 1, 'a deleted headline is more than one change')
  putBack(cut.tree, live.tree, 'h', second.id)
  want(same(cut.tree, live.tree), 'an undone headline is not where it was')
  putBack(now.tree, live.tree, 'f', c)
  putBack(now.tree, live.tree, 'f', gone)
  want(same(now.tree, live.tree), 'undone features are not where they were')
  return failures
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
  const failures = await checkEditor()
  for (const f of failures) console.error(`FAIL ${f}`)
  if (failures.length) process.exit(1)
  console.log('Editor OK')
}
