// Every feature on the landing page: its label, how much it matters (`step`,
// which is also the label's colour and size) and one text for each game that
// has it, three lines on a card at most. `both` is the text of both games.
// Its pictures are `<id>-1` (PoE 1) and `<id>-2` (PoE 2) in shots.json.
export const AREAS = [
  { id: 'price', name: 'Price check' },
  { id: 'filter', name: 'Loot filter' },
  { id: 'search', name: 'Quick search' },
  { id: 'money', name: 'Profit and prices' },
  { id: 'maps', name: 'Maps' },
  { id: 'builds', name: 'Builds, crafting and trade' },
  { id: 'campaign', name: 'Campaign and lab' },
  { id: 'app', name: 'The overlay' }
]

// Smallest first, as the loot filter's steps.
export const STEPS = ['small', 'normal', 'decent', 'big', 'tink']

export const FEATURES = [
  // Price check
  { id: 'price-check', area: 'price', step: 'tink', name: 'Price check', keys: ['Ctrl', 'D'],
    poe1: 'Searches the trade site for the item under the cursor, its mods ticked by tier. Listings show sockets, defences and rolls in columns, marked above or below yours.',
    poe2: 'Searches the trade site for the item under the cursor, its mods ticked by tier. Listings show each roll in its own column, marked above or below yours.' },
  { id: 'instant-price', area: 'price', step: 'big', name: 'Instant price',
    poe1: 'Currency, gems, maps and cards get their poe.ninja price at once, with a 24 hour, 3 day or 7 day chart. No trade search is used until you ask for listings.',
    poe2: 'Currency, runes, gems and waystones get their poe.ninja price at once, in exalts and divines, with a chart. No trade search is used until you ask for listings.' },
  { id: 'listing-tooltip', area: 'price', step: 'decent', name: 'Listing tooltip',
    both: 'Hover a listing for the whole item. Every mod shows its tier, its roll range and where the roll lands in that range as a percentage.' },
  { id: 'open-affixes', area: 'price', step: 'decent', name: 'Prefixes, suffixes and open slots',
    both: 'A rare\'s mods sit under Prefixes and Suffixes with their tiers. Click "1 empty" to search for items that still have an open slot on that side.' },
  { id: 'mod-menu', area: 'price', step: 'normal', name: 'Mod menu',
    both: 'Right-click a mod to search only it, set its minimum to a tier or a percentage of your roll, or remove it from the search.' },
  { id: 'add-mod', area: 'price', step: 'decent', name: 'Add any mod',
    both: 'Add mods the item doesn\'t have, in the trade site\'s own groups: And, Not, If, Count and Weighted sum.' },
  { id: 'price-history', area: 'price', step: 'normal', name: 'Last league\'s prices',
    both: 'Draws the item\'s price this league over the same days of last league. Hover a day for both prices.' },
  { id: 'unid-uniques', area: 'price', step: 'big', name: 'Unidentified uniques',
    both: 'Works out which unique an unidentified item is from its art, then prices it. If several fit, each one is listed with its price.' },
  { id: 'base-uniques', area: 'price', step: 'normal', name: 'Uniques on this base',
    both: 'A normal, magic or rare base lists the uniques it can become, each with its price.' },
  { id: 'unique-premiums', area: 'price', step: 'normal', name: 'Unique versions',
    poe1: 'Shows what 6-link, 5-link, corrupted, foil and Foulborn copies of a unique cost against a plain one. Click one to search for it.',
    poe2: 'Shows what a corrupted or extra-socket copy of a unique costs against a plain one. Click one to search for it.' },
]

export const featuresOf = (game) => FEATURES
  .filter(f => f.both || f[game])
  .map(f => ({ id: f.id, area: f.area, step: f.step, name: f.name, keys: f.keys, text: f[game] ?? f.both, shot: `${f.id}-${game === 'poe1' ? 1 : 2}` }))
