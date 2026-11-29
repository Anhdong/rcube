# rcube

A vim-style **3x3 speedcubing timer** for the Linux terminal, written in Rust
with [ratatui](https://ratatui.rs) and crossterm.

## Features

- Big block-digit timer in the centre that changes colour with its state
- WCA-style 15 s inspection with automatic +2 (after 15 s) and DNF (after 17 s)
- Time hidden while solving and replaced by a white `SOLVING`
- Result list with an ao5 next to every result, plus ao12, ao100, mean and bests
- Statistics centred under the timer
- Scramble centred above the timer, with some margin to the screen edge; compact cube net (U / L F R B / D) in the bottom-right corner
- Results panel (bottom-left) sized for the last 5 solves; the selection scrolls through older ones
- Details window for the highlighted solve (`Enter`): time, penalty, averages, date and scramble
- Clean screen: all key bindings live in a help window, opened with `?`
- Typing mode (`m`, or `--typing`): type a time like `1234` instead of timing it
- Vim-style navigation and editing of results
- Single-file JSON storage that is easy to back up
- Works over SSH; clipboard copy via `wl-copy`, `xclip`, `xsel` or OSC 52

## Build and run

```sh
cargo build --release
./target/release/rcube      # or: cargo install --path .
```

Rust 1.80+ recommended (developed and tested with 1.89).
Dependencies: `ratatui`, `rand`, `serde`, `serde_json`.

### Options

```
--tap            start in tap mode (`t` inside rcube can still switch to hold mode)
--typing         start in typing mode (`m` inside rcube switches back to the timer)
--no-inspect     disable the 15 s inspection
--data <FILE>    use a different solves file
-h, --help       show help
```

## Keys

Press **`?`** (or `F1`) inside rcube to see the key bindings; `?`, `F1`, `Esc`
or `q` closes the window again, `j` / `k` scroll it on small terminals. The
help is available when the timer is idle (not during inspection or a solve).

The results list shows the newest solve on top, so `k` moves up (newer) and
`j` moves down (older).

| Key                       | Action                                                          |
|---------------------------|-----------------------------------------------------------------|
| `space`                   | inspect, hold (turns green), release to start, `space` to stop  |
| `h` `j` `k` `l`, arrows   | move between results (`k` `h` `Up` `Left` = newer, `j` `l` `Down` `Right` = older) |
| `g` / `G`, Home / End     | newest / oldest result                                          |
| `Enter`                   | show the details of the selected result in a window             |
| `2` or `+`                | toggle +2 on the selected result (in typing mode only `+`)      |
| `d`                       | toggle DNF on the selected result                               |
| `Delete` (or `x`)         | delete the selected result                                      |
| `u`                       | undo the last delete                                            |
| `r`                       | new scramble                                                    |
| `y` / `Y`                 | copy the scramble / copy the selected result's scramble         |
| `m`                       | switch between timer mode and typing mode                       |
| `t`                       | switch between hold mode and tap mode                           |
| `?` / `F1`                | show / hide the help window                                     |
| `Esc`                     | cancel inspection, or discard a running solve                   |
| `q`, `Ctrl-C`             | quit                                                            |

Ctrl/Alt combinations are never treated as commands (so `Ctrl-X` can not delete
a solve); only `Ctrl-C` is special.

### Typing mode

For times you took with another timer (or a physical one), press `m` (or start
with `--typing`). The clock then shows `--.--` and the timer is off: `space`
does nothing. Only digits and one `.` are accepted:

| Typed     | Time    | Rule                                                   |
|-----------|---------|--------------------------------------------------------|
| `1234`    | 12.34   | without a dot the digits are hundredths of a second    |
| `5`       | 0.05    |                                                        |
| `12.`     | 12.00   | a dot marks where the seconds end                      |
| `.5`      | 0.50    |                                                        |
| `.123`    | 0.12    | decimals beyond the second are cut off, not rounded    |

The clock shows the time as it will be saved while you type. `Enter` saves it
with the current scramble (`0.00` is refused), `Backspace` deletes a
character, `Esc` clears the input. With nothing typed, `Enter` still opens the
details window. Times up to 9999.99 s are accepted.

All other keys keep working, with one change: `2` is a digit here, so use `+`
(Shift-`=` on most layouts) to toggle +2. `t` (hold/tap) belongs to the timer
and is ignored until you switch back with `m`. `m` is only available when no
solve is in progress, and switching clears the typed input.

### Solve details window

`Enter` opens a window with everything about the highlighted solve: the time
as it counts (with +2 or DNF applied), the raw time, the penalty, the ao5 /
ao12 / ao100 ending at that solve, whether it is a best single or best ao5,
when it was solved (UTC) and its scramble.

While the window is open, `h` `j` `k` `l` / arrows / `g` / `G` / Home / End
browse to other solves and the window follows the selection. `Enter`, `Esc`
or `q` closes it (`q` does not quit). Editing keys do nothing while it is open;
close it first. It is only available when no solve is in progress.

## Timer colours

| Colour | Meaning                                                              |
|--------|----------------------------------------------------------------------|
| White  | idle, and the "SOLVING" text while the timer runs                    |
| Red    | inspection countdown, or a DNF result                                |
| Green  | space is held and ready, or the shown result is a best single / ao5  |

## Hold-to-start needs key-release events

Terminals normally report only key presses. rcube requests key-release
events through the kitty keyboard protocol (supported by kitty, foot, Ghostty,
recent Alacritty, and WezTerm with `enable_kitty_keyboard = true`). If the
terminal does not support it (for example GNOME Terminal), rcube starts in
**tap mode** and shows `[tap mode]` in the footer:
`space` = inspect, `space` = start, `space` = stop. `--tap` starts in tap mode
even on a capable terminal; `t` switches between the two modes at any time
the timer is idle or inspecting (hold mode only if the terminal supports it).

In hold mode, the first `space` starts the inspection. To start the solve, press
and **hold** `space` until the timer turns green (0.3 s), then release. Letting
go too early silently returns to the inspection (or to idle if there is none);
just try again.

The timer cannot get stuck when the terminal's key events don't match the
physical key:

- Auto-repeat of a held key is ignored. Terminals report it either as a stream
  of presses (presses less than 0.9 s after the previous space event while the
  key is considered down) or, on X11-like systems, as "release + press" pairs
  every ~25 ms. A release is held back for 40 ms, and a press right behind it
  cancels it, so a held key stays held. Real releases keep their exact
  timestamp, so the solve starts at the moment you let go.
- If the terminal claims key-release support but never delivers a release, rcube
  notices on the second press and falls back to tap mode on the fly (with a
  message).
- If a single release is lost on a terminal that normally sends them (for
  example because the window lost focus mid-press), the next `space` press acts
  as that release. `Esc` always cancels.

In tap mode a held key (auto-repeat) is told apart from deliberate taps:
space events that follow each other within 0.12 s are an auto-repeat stream and
are ignored, and a press is also ignored when it comes too soon after the last
accepted one: within 0.15 s when it would stop the timer (so sub-second solves
can still be stopped) and within 0.7 s when it would start the solve after the
inspection (the first auto-repeat of a held key arrives 0.25-0.66 s after the
press). Repeatedly tapping `space` is never swallowed forever. After a solve
ends, space is ignored for 0.15 s.

## Layout

```
                       scramble moves (centred)

                            big timer

 .- results (n) ---.        badge                    .- scramble -.
 | #   time    ao5 |   ao5 / ao12 / ao100 / mean     |  cube net   |
 | 8  10.21   9.86 |      best / best ao5            |  (compact)  |
 | ...  5 rows     |                                 |             |
 '- 12/12 ---------'                                 '-------------'
 ? help
```

The two bottom panels always have the same height: borders, the header, and
five solves. Move the selection (`k`/`j`, `g`/`G`, arrows) to scroll the list;
the bottom border shows the position (`4/12`) once there are more than five
solves.

The badge and statistics are centred on the screen, as long as the window is
wide enough (about 117 columns with both panels visible). On narrower windows
they sit in the column between the two panels instead.

The results panel needs 75 columns, the cube net 104 (the statistics line
needs 57 columns of room). When the window is short, the bottom row shrinks
first, keeping the timer at least 7 rows tall.

The solve details window and the help window are pop-ups drawn in the middle
of the screen on top of everything else.

## Data storage

All solves live in one human-readable file:
`$XDG_DATA_HOME/rcube/solves.json` (default
`~/.local/share/rcube/solves.json`). **To back up, copy that file.**

```json
{
  "format": "rcube",
  "version": 1,
  "solves": [
    {
      "id": "019350a1b2c3a1b2c3d4",
      "event": "333",
      "time_ms": 12345,
      "penalty": "none",
      "scramble": "R U R' U' ...",
      "timestamp": 1732100000000
    }
  ]
}
```

- `time_ms` is the raw time; `penalty` (`none`, `plus2`, `dnf`) is stored
  separately, so toggling a penalty never loses information.
- `event` allows other puzzles to share the file later. Solves of events this
  version does not know are preserved untouched.
- `id` is unique and time-sortable, so files from two machines can be merged.
- `timestamp` is Unix milliseconds; the details window shows it as UTC.
- Writes are atomic (temp file, fsync, rename, directory fsync), a failed write
  leaves no stray temp file, and the previous file is copied to
  `solves.json.bak` on every start.
- A corrupt or unsupported file is never overwritten: rcube refuses to
  start and explains why.

## Code layout

```
src/main.rs       terminal setup, event loop, command-line options
src/app.rs        state machine (idle / inspect / hold / run), key handling, help and details state
src/ui.rs         rendering: results, timer, scramble panel, help and details windows
src/big.rs        big block-letter font (three sizes, chosen to fit the window)
src/cube.rs       sticker-level cube model used for the scramble preview
src/scramble.rs   random-move scramble generator (20 moves, no redundant turns)
src/stats.rs      ao5 / ao12 / ao100, mean, record tracking (cached in `Stats`)
src/typed.rs      typing mode: parsing and limits of the typed time
src/store.rs      JSON persistence
src/clipboard.rs  clipboard helpers
```

## Testing

`cargo test` runs the unit tests covering cube moves and net orientation,
scramble rules, typed-time parsing and typing mode, averages with DNF and +2, record and mean caching, the timer
state machine in both hold and tap mode (including auto-repeat, lost key
releases and terminals that never send releases), the help and details windows
(opening, closing, browsing, space bookkeeping, timestamp formatting), storage
round-trips, and rendering at many terminal sizes (panel geometry, the
5-solve results window and its scrolling, centred scramble text and
statistics, the compact cube net, both pop-up windows, no panics).

The release binary was also driven through a pseudo-terminal, once as a legacy
terminal (tap mode) and once emulating a kitty-protocol terminal (hold mode),
including terminals that announce key-release support but never send
releases, or fabricate one right after every press.
Clipboard integration and real-terminal appearance have not been tested.

## Limitations and ideas

- 3x3 only for now; the `event` field in the data file is the hook for other puzzles.
- All solves share one list (no sessions yet).
- The results panel is hidden below 75 columns, the cube net below 104.
- The details window shows times in UTC and does not draw the scramble's cube net.
- Two rcube instances sharing one solves file overwrite each other's changes
  (last writer wins); run only one at a time per file.
