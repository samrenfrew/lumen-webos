# Liquid motion

Sam tunes each animation in the Lumen Motion Lab before it is built into the native app. The lab is a claude.ai artifact:
https://claude.ai/artifact/3WDs4dNUVM5H1qEvrbMo65. It shows the app's motion as it is now beside a proposed liquid version, with
sliders, and "Copy my settings" gives the numbers. Those numbers become `look.rs` values and spring settings in `anim.rs`. The lab
draws its liquid with a WebGL shader built the same way as `liquid.rs`: rounded shapes, each with a pointed tail and a blunt swell,
joined softly.

The idea behind all of it: something coming into the frame from above is a drop that falls, splashes and spreads into a pool.
Something moving sideways, like focus between the top buttons, is a bead of water with a finger drawn through it.

## Decided (2026-11-28)

- **Top buttons:** the drop moves between the three top buttons only. It was tried on the Control Center buttons and didn't work
  there. Built, with Sam's lab settings already in `look.rs` (`cc_point` 0.5, `cc_reach` 0.4, `cc_flare` 0.3, `cc_bridge` 0.5).
- **Control Center lists:** Sam likes the Sound list pouring out of its button, with the widening and the rows playing at the same
  time. On the TV the merged-glass version, seven shapes over a big area, lagged badly. The TV's graphics chip copes with the liquid
  on small areas like the top buttons, not on big ones. Each row is now its own glass (`PLAN.md`, Verify).
- **Home row and the full page of apps:** Sam first kept the old motion, then asked for the lab's version, built in
  `native/lumen/src/tile_motion.rs`. The focused tile rises on a spring (`row_lift_ms` 320, `row_lift_bounce` 0.35) and stretches
  back toward the tile focus came from, sideways along a row and upward or downward between rows of the full page (`row_stretch`
  0.2, `row_stretch_ms` 420). Pressing past the end of a row pulls the row 10 px and it springs back (`row_end_pull`,
  `row_end_bounce` 0.4). OK squashes the tile (`row_press_depth` 0.2, `row_press_ms` 380, `row_press_bounce` 0.45). The press depth
  is shared with the top buttons, as in the lab. Live TV channel tiles keep the old motion.
- **Folders:** built at the lab's defaults, untuned, because Sam has no folders.
- **Guide:** not tuned yet.
- **Settings and the Guide from Home:** the backdrop fades in, then the header, side card and rows rise one after another on a
  spring with a small overshoot, stretched tall while they rise and squashed as they come back (`curtain.rs`, `arrive_*`). The
  whole arrival is under about 520 ms, inside the usual 200 to 500 ms guidance for a full-screen change, and keys work at once.
  The screen is drawn once a frame into one picture and moved in strips, so no draw code in Settings or the Guide changed.
- **Messages:** signed off in the lab and built in `native/lumen/src/message.rs` (`msg_*` look values). Below.

## Messages

Messages move to the top centre of the screen, between the clock and the top buttons. At the bottom they covered the Dock, and under
the top buttons they would land on Control Center. In the lab the message's middle is at y 77 on a 1920 x 1080 screen, 58 px tall,
as wide as its words plus 56 px.

**Coming in.** A bead of water falls from above the top edge, its tail pointing up, speeding up as it falls. It lands where the
message's middle will be, then spreads sideways into the full message. Width leads and height follows a moment later, so it lands flat
and then fills out. The bottom bulges a little as it lands, and the whole message wobbles once as it reaches full width. The bead
melts into the message over 180 ms as the message grows. The words fade in after the landing.

**Going out.** The way in, played backwards at the same speed, with two changes:

- No wobble. The width and height only ever shrink, so the message starts pulling in at once.
- The bead's rise off the top edge starts slow and speeds up. Played straight backwards, the fall's speeding-up curve would make it
  leave fast and then slow down.

A finger-drag exit was tried first and rejected. Long messages left the screen before they had pulled in to a round drop.

Sam's settings:

| Setting | Value | What it does |
| --- | --- | --- |
| `msg_bead` | 0.6 | Bead size, as a share of a top button's radius (29 px) |
| `msg_fall_ms` | 260 | Fall from above the top edge to the landing |
| `msg_spread_ms` | 460 | Spread sideways into the full message |
| `msg_spread_bounce` | 0.38 | Wobble as it reaches full width |
| `msg_squash_ms` | 60 | Height starts this long after width |
| `msg_splash` | 0.1 | Bulge at the bottom as it lands, as a share of half the height |
| `msg_ink_wait_ms` | 140 | Words fade in (200 ms) this long after the landing |
| `msg_merge` | 28 | How softly the bead joins the message |
| `msg_hold_ms` | 4000 | Time on screen before it leaves |
| way out speed | 1 | 1 is the same speed as the way in |

The fall uses the curve (0.5, 0, 0.9, 0.6) from above the top edge (two bead radii up) to the landing. The rise uses the same curve,
mirrored. The landing bulge grows over 110 ms, then settles over `msg_spread_ms` x 1.4.

Messages are small, like the top buttons, so the liquid shader should keep up on the TV. That still needs checking.
