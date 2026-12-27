// What players type, taken from the renderer's own tests of the search, and
// words on the way to them: a search answers every key pressed.
import fs from 'fs'
import path from 'path'

const TESTS = path.resolve(__dirname, '../../../../renderer/test/woke')
/** The list of a palette test. */
function listed (file: string): string[] {
  const text = fs.readFileSync(path.join(TESTS, file), 'utf8')
  const list = /const QUERIES = (\[[\s\S]*?\n\])/.exec(text)![1]
  // eslint-disable-next-line no-new-func
  return new Function(`return ${list}`)() as string[]
}
const MORE = {
  poe1: [
    'kaom', 'KAOMS  HEART', 'morrigan', 'black mórrigan', 'min dam', 'orb of', 'the', 'a', 'ex', '  mage  ', 'foulborn', "watcher's eye", 'heist', 'blueprint', 'vaal orb',
    'frost breath', 'threestep assault', 'kaltenhalt', 'magblood', 'headhuntr', 'iir', 'es ring', 'rarity 50', 'foulborn life', 'can roll crit', 'implicit bow', 'energy shield body', 'mom', 'max res amulet',
    '10 divines', '3 ex in c', '1.5k c', '0.1 + 0.2', '200 + 10%', '(2+3)*4', '2^10', '1/0', '70x38', '1,200 / 3', '5 div - 20 c', 'chaos orb', '100 fusing', '20 alch', 'mirror in div', '1 mirror',
    'league end', 'next league', 'reset', 'daily', '6l recipe', 'gcp recipe', 'vendor', 'regal recipe', 'chance', 'fusing', 'the nurse', 'brother', 'apothecary', 'mageblood card', 'city square', 'cemetery', 'scry',
    'bench life', 'craft res', 'reforge crit', 'harvest', 'map mod', 'beast', 'fenumal', 'plagued', 'split beast', 'blood altar', 'vaal haste', 'elder gem', 'iron reflexes', 'scion', 'witch', 'occultist', 'life mastery',
    'anoint', 'anoint life by name', 'golden oil', 'teal oil', 'heart of darkness', 'cannibalistic rite', 'forbidden flame', 'elementalist', 'watcher discipline', 'zealotry', 'arakaal', 'gruthkul',
    'it that fled', 'syndicate', 'cameria', 'gravicius', 'chaos viscera', 'lightning viscera', 'tattoo', 'flip', 'scarab flips', 'delirium orb', 'valdo mageblood', 'voidborn', 'reliquary key',
    'unique', 'unique ring', 'uniques', 'leveling wand', 'uniques under 5c', 'wand under 20c', 'chase jewels', 'top weapons', 'best flasks', 'uniques level 12', 'boots level 20',
    'ring bases', 'bases for boots', 'claw bases', 'essence ring mods', 'boots essence mods', 'body armour mods', 'mods for amulet', 'mace mods', 'spirit', 'attack speed', 'all res', 'where to get crit', 'life sources',
    'fire skills', 'totem spells', 'trap skills', 'aura skills', 'curse gems', 'support', 'what is onslaught', 'fortify', 'ignite', 'impale meaning', 'quality gems', 'quality flask', 'catalysts', 'quality currency', 'catalyst attributes',
    'regex life 80', 'regex ilvl', 'regex ms', 'stash search all res 12', 'regex level of all', 'dps 100-200 + 50-60 1.3', 'xp 95 83', 'xp 100 t17', 'xp 80 t1', 'mageblood trend', 'history of divine orb', 'mageblood versus headhunter', "kaom's heart vs belly of the beast",
    'trade boots 30 ms 70 life', 'trade weapon 400 pdps', 'trade headhunter', 'buy mace 300 dps', 'trade helmet 100 es', 'trade 80 life', 'wtb ring 30 all res 20 str', 'trade nonsense 40 zorg',
    'of the titan', 'vaporous', 'tyrannical', 'dictator longsword', 'gale boots of haste', 'seraph helmet', 'sapphire ring', 'hale boots', 'golden page', 'book of skill', 'open settings', 'settings', 'text size', 'hotkeys settings', 'report', 'help', 'essence farm', 'headhunter vs', 'splinters bulk',
    'chaos', 'timeless', 'timeless jewel', 'glorious vanity', 'simulacrum', 'sacrifice', 'stygian vise', 'abyss jewel', 'chisel', 'blessed', 'jeweller', 'jewellers', 'wisdom', 'awakener', 'orb of dominance', "hunter's exalted orb"
  ],
  poe2: [
    // Every kind of answer of PoE 2's own at least twice.
    'waystone planner', 'waystone plan pack', 'waystone plan monster rarity', 'waystone planner waystones', 'dangerous waystone mods', 'desecrated waystone mods', 'fire waystone mod', 'waystone mods', 'waystone mods more pack size', 'best waystone mods for effectiveness',
    'breach tablet mods', 'delirium tablet mods', 'tablet mods rarity', "collector's", 'of the cartographer', 'breeding mod', 'remnant mods', 'remnant crit', 'expedition remnant monsters', 'sagas', 'logbook mods', 'logbook boss',
    'expedition prices', 'abyss prices', 'delirium', 'ritual', 'trials prices', 'citadels', 'conquerors loot', 'juice breach', 'juice bosses', 'gold juice', 'tablets for rarity', 'juice waystones', 'juice advisor', 'juice encounters',
    'omen guide', 'omens for chaos orb', 'omen of the hunt', 'omen of light', 'runes for boots', 'soul cores', 'idols', 'legacies', 'socketables', 'abyssal eyes', 'helmet mana', 'gloves attack speed', 'mace runes', 'body armour soul cores',
    'grudgelash', 'the black crow', 'burial bog', 'vaal max res', 'vaal mace', 'vaal movement speed', 'corrupt ring life', 'vaal shield', 'drought iii', 'time paradox 2', 'blood mist', 'ghastly scythe', 'afflictions', 'exchange', 'exchange divine', 'flip exalted', 'towers', 'atlas progress',
    'charms', 'all flasks', 'greater essence of ice', 'essence of the breach', 'weapon phys', 'ring cold res', 'jewel mods', 'charm charges', 'es body armour', 'with bows', 'unid ruby ring', 'unidentified gemini bow', 'unid silk robe',
    'kaom', "KAOM'S", 'the', 'a', 'ex', '  head  ', 'orb of', 'rune', 'perfect', 'greater jeweller', 'lesser', 'regal', 'vaal orb', 'chance', 'annul', 'mirror of kalandra', 'mirrr', 'hedhunter', 'exaltd orb', 'headhunter', 'temporalis', 'astramentis', 'adonia', 'atziris disdain',
    '10 divines', '3 div in ex', '1.5k ex', '0.1 + 0.2', '(2+3)*4', '50 / 7', '5 div - 20 ex', '1 mirror', '1 mirror in div', '100 chaos', 'day', 'countdown', 'reforge', '3 to 1',
    'ruby ring', 'sapphire ring', 'stellar amulet', 'expert', 'boots', 'gloves', 'gemini bow', 'quarterstaff', 'focus', 'tower shield', 'sceptre',
    'fireball', 'ice nova', 'comet', 'grenade', 'arc', 'support', 'fire penetration', 'lineage', "dialla's desire", 'cast on crit', 'herald', 'spirit gem', 'uncut support', 'uncut spirit gem level 19',
    'essence of the body', 'essence of', 'life essence', 'perfect essence', 'essence boots', 'fire essence', 'omens', 'sinistral', 'dextral', 'annulment omen', 'omen exalt', 'homogenising', 'ancient rib', 'jawbone', 'desecrate',
    'vaal ring', 'vaal amulet', 'corrupt', 'vaal body armour', 'vaal jewel', 'desert rune', 'iron rune', 'storm rune', 'rune boots', 'rune weapon', 'talisman', 'soul core of', 'idol', 'max life rune', 'rune of', 'thesis',
    'life helmet', 'life ring tiers', 'spirit amulet', 'boots movement speed', 'crit bow', 'es body', 'fire res ring', 'mod tiers', 'body armour life',
    'waystone tier 15', 'waystone 16', 'map', 'maps', 'savannah', 'steaming springs', 'vaal city', 'hideout', 'citadel', 'copper citadel', 'corruption', 'untainted paradise', 'bluff', 'lost towers', 'irradiated', 'overseer tablet', 'any tablet', 'precursor tablet',
    'chaos trial', 'trial of chaos', 'trial of the sekhemas', 'honour', 'relic', 'djinn barya', 'inscribed ultimatum', 'tribulation', 'zarokh', 'trialmaster',
    'instil life', 'anoint', 'distilled ire', 'diluted', 'paranoia', 'emotion', 'heart of ice', 'chaos inoculation', 'mind over matter', 'eternal youth', 'pain attunement', 'witchhunter', 'invoker', 'cluster',
    'unidentified heavy belt', 'unid', 'unid belt', 'unid utility belt', 'what is blind', 'freeze', 'electrocute', 'armour break', 'ignite', 'heavy stun',
    'uniques', 'unique ring', 'uniques lvl 30', 'leveling wand', 'chase jewels', 'uniques under 5 div', 'boots level 20', 'ring bases', 'bases for boots', 'quarterstaff bases', 'boots essence mods', 'body armour desecrated mods', 'ring genesis mods', 'mace alloy mods', 'boots rune mods', 'mods for amulet', 'crossbow mods',
    'movement speed', 'skill levels', 'all res', 'life sources', 'staff skills', 'fire spells', 'totem skills', 'mace skills', 'quality gems', 'quality armour', 'catalysts', 'catalyst mana', 'quality flask', 'regex spirit 30', 'regex ms 30', 'regex ilvl 82', 'regex crit 20', 'dps 100-200 + 50-60 1.3', 'xp 95 t16', 'xp 80 70', 'mageblood vs headhunter', 'divine trend', 'headhunter history',
    'trade boots 30 ms 70 life', 'trade quarterstaff 400 pdps', 'trade headhunter', 'buy mace 300 dps', 'trade helmet 100 es', 'trade amulet 40 spirit', 'trade 80 life', 'trade body armour 100 es max level 60', 'irradiated tablet 8 uses', 'of the titan', 'vaporous', 'gale boots', 'hale ruby ring',
    'settings', 'text size', 'hotkeys settings', 'report', 'essence farm', 'splinters bulk', 'gembloom', 'venom draught', 'mercury', 'flask', 'mana flask', 'thawing charm', 'thawing', 'sale', 'worth', 'juice map', 'plan', 'deaths', 'last death', 'evasion', 'armour', 'energy shield evasion', 'quest', 'gem', 'exceptional', 'verisium', 'fragment', 'splinter', 'simulacrum', 'breachstone', 'logbook', 'audience with the king', 'ancient crisis fragment', 'arbiter of ash', 'xesht', 'olroth'
  ]
}
// Typed a letter at a time.
const TYPED = {
  poe1: ['mageblood', 'divine orb', 'shagreen boots', 'item rarity', 'the doctor', 'vaal regalia', 'trade ring 70 life', '2 div + 30c', 'anoint life', 'boots under 1 div', "dictator's siege axe", 'watcher', 'market', 'resolute technique'],
  poe2: ['headhunter', 'divine orb', 'heavy belt', 'item rarity', 'lightning arrow', 'waystone mods more rarity', 'trade ring 70 life', '2 div + 30 ex', 'anoint life', 'life boots', 'dictator crossbow', 'omen of whittling', 'essence of the body', 'breach tablet 10 uses']
}
export function queries (game: 'poe1' | 'poe2'): string[] {
  const own = listed(game === 'poe1' ? 'search-palette.test.ts' : 'poe2/search-palette-poe2.test.ts')
  return [...new Set([...own, ...MORE[game], ...TYPED[game].flatMap(q => Array.from({ length: q.length }, (_, i) => q.slice(0, i + 1)))])]
}
