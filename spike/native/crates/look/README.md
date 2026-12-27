# See the native windows while working on them

`look.sh` (in `spike/native`) opens one of the app's windows on a Linux machine, on a screen nobody sees:

```
./look.sh pic out.png filter poe2                              one picture
./look.sh pic out.png price poe1 unique-kaoms-heart            another item: a file of testing/fixtures/items (poe2 for PoE 2)
./look.sh pic out.png filter -- mousemove 200 100 click 1      press something first (xdotool's words)
./look.sh live card poe1                                       stays open; edits to the code show in it
./look.sh do key 0                                             press something in it
./look.sh shot out.png                                         its picture now
./look.sh stop
```

What it shows: `price`, `filter`, `card` (Alt + F) and `dock`, in both games. The dock takes `flat`, `welcome` and `names` in place of an item (`dock poe2 flat+welcome`). Prices are the saved ones the checks use and
nothing is fetched. Settings and filters go in a folder of the run, never the real ones. Pictures come at twice the size;
`SCALE=1` for the real one. Places for `mousemove` are pixels of the picture.

Good to know
- `LOOK_SET="woke.textScale=150 woke.uiSize=160 woke.density=compact" ./look.sh pic ...` draws it in another look (Settings › Look; the names are in `crates/ui/src/look.rs`).
- Item art comes from `testing/fixtures/icons`. An item without a picture there has none here either.
- Built with this crate only. The app never has `hot-reload`.
- The tools it needs (Rust's settings, a screen, dx 0.7.10) are in `/home/guy/work/rust` on the devbox. Elsewhere, set `LOOK_TOOLS`
  or have `Xvfb`, `xdotool`, `dx`, Mesa's Vulkan driver and Python with Pillow installed.
- On Windows, `cargo run -p woke-look -- filter poe2` opens the same window; `look.sh` is for Linux.
