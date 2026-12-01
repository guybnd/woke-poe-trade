# What's new lines, one file per pull request

A pull request that adds a What's new line adds `<branch>.ts` here:

```ts
import type { NewsItem } from '../news'

export default [
  { id: 'my-feature', since: '1.330.26', wmType: 'woke-net-worth', goto: 'holdings', name: 'Net worth', note: 'New: ...' },
] satisfies NewsItem[]
```

Same fields and rules as the `NEWS` list in `../news.ts` (see CLAUDE.md, "Every
new feature goes in What's new"). One file per pull request means two pull
requests never touch the same lines, so merging one never puts the others in
conflict. Lines from here show before the ones in `news.ts`, newest release
first. Expired files can be deleted whenever convenient.
