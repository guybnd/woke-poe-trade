# Release notes for the next release

Each pull request adds its own file here, `release-notes/<branch>.md`, with its
user-facing line (a Markdown bullet, `- Area: what changed for the player.`).
One file per pull request means two pull requests never edit the same lines, so
merging one never puts the others in conflict and they don't have to take in
master and run CI again.

`release-next-notes.md` at the top level holds the notes written before this
folder existed. Leave it alone; add a file here instead.

At release time, `node scripts/release-notes.mjs` prints every note (the old
file first, then these in the order they reached master), ready for the release
body. `node scripts/release-notes.mjs --fold` moves them into
`release-next-notes.md` and deletes the files, for the release pull request.
