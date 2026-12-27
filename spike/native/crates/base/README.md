# woke-base

The small helpers more than one crate needs: whole-file writes, time, and
JavaScript's way with numbers and text. No packages and no Windows crate, so
any crate can use it.

- `file`: `whole` writes beside a file and swaps it in. What differs between
  its callers is an argument: the name beside, the waits while another program
  holds the file, and whether it is flushed to the disk. `keep` is it for what
  the player would miss, `cache` for what can be had again. `load` is what a
  store starts with: a damaged file is put aside, and one that is there but
  can't be read is left alone by `keep` until a read works. What goes through
  `cache` is simply read.
- `sync`: `lock` and `anyway` for locks that a panic elsewhere left behind,
  and `on_panic` to take back "under way" when others wait for its end.
- `node`: Node's words for a failed file call, which reach the page and the log.
- `time`: the clock and ISO dates.
- `place`: where a window stands, dragged and sized.
- `spawn`: a thread with a name, so that what it costs has an owner.
- `num`, `text`: rounding, the middle of a list, UTF-16 lengths, base36, base64.

`woke_core::js` and `woke_net::js` give out the ones their own callers know
from there.

## Kept apart on purpose

- `install`'s writes wait for any error but a missing file, and start again
  from the writing: antivirus stops new programs in other ways too.
- `setup`'s `write_atomic` also takes "busy" for held, and tells which call failed.
- `pob`'s error words: the page looks for its codes, which are fewer than Node's.
- `num::round` and `num::half_up`: they differ just under a half.
- `net`'s reader of a travel pass and `loot`'s of a shared code: they refuse
  what isn't base64, each in its own way, where `text::from_base64` skips it.
- `price::maps::num` and `pob::text::show`: no "1e+21", unlike `net`'s `num`;
  `loot`'s `num` goes through ryu-js, on which the filter's bytes depend.
- `loot`'s `number`: it reads "Infinity", `core`'s doesn't.
- `price`'s `fixed`: it finds a half by scaling, `net`'s in the exact digits.
