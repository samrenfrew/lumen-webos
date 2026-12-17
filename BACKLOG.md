# Backlog

## Runtime icon pack from a URL
**Origin:** PR 4 (closed 2026-10-27) generated a matching tile for every app and baked it into the build. Sam declined it: a fixed app list means icon PRs to maintain and a bigger install. The icons the TV supplies are low quality, though.
**Idea:** One Settings field, "Icon pack URL", points at a folder on any web server with an `index.json` that maps app ids or titles to image files. Lumen fetches the index at launch, and `packIcon` checks it first. Unlisted apps and an unreachable server fall back to today's icons.
**Context for next agent:** The build-time pack already exists (`app/vite.config.ts:54`, `packIcon` in `app/src/lib/apps.ts:46`); this is its runtime version. Lumen ships the loader and the documented `index.json` format only, never icons. Tiles stay flat images; any gradient comes from Lumen's CSS, as the focus overlay already does. Decide: whether to cache the images or rely on the browser, and how to enter a URL without painful remote typing (a QR code or phone input could come later). Works on a non-rooted TV because it needs only the network.

## Video on Lumen's screensaver
**Origin:** Screensaver without Immich (2026-10-27). The simplest version shows wallpaper pictures or Immich photos only.
**Idea:** Add Video as a third choice under Settings > Screensaver > Show, so Lumen's screensaver plays the video wallpaper's places with the clock on top.
**Context for next agent:** `app/src/components/Ambient.tsx` crossfades still pictures; the video player lives in `app/src/lib/wallpaperVideo.ts`. Decide whether it reuses the home screen's video places or gets its own, and check the TV's weak graphics chip can play video under the status overlay. `watch.sh` already ends LG's screensaver while the video wallpaper plays in front.

## Separate pictures for the screensaver
**Origin:** Screensaver without Immich (2026-10-27). Lumen's screensaver reuses the pictures picked for the home screen.
**Idea:** Let the screensaver have its own picks, for example landscapes on the home screen and art on the screensaver.
**Context for next agent:** Today `Ambient` gets `config.wallpaperPicks`. A second store needs its own picker entry point without duplicating the Choose wallpaper page; decide where it lives in Settings > Screensaver.

## Switch off only LG Home's preload, not the whole preload manager
**Origin:** 2026-11-02. The preload manager kept opening LG Home (the stand-in) over iPlayer, so `watch.sh` now stops the preload manager outright.
**Idea:** Find what keeps setting `com.webos.app.home` back to `true` in `/var/preferences/webos-preload-manager-conf.json` (it was off at 08:21 and back on before 11:03), and stop that, so YouTube and Live TV can preload again.
**Context for next agent:** `setPreloadPolicy` answers true but changes nothing live. `/etc/palm/webos-preload-manager-conf.json` has Home `true` built in, and the binary also reads `/var/preferences/webos-preload-manager-debug-conf.json`, which might win. Notes: `docs/keep-alive.md` (preload paragraph). Check with `grep preloadmanager /var/log/messages` on the TV.

## Stadia drop: release held buttons and pause the game
**Logged:** 2026-11-13
**Origin:** Stadia drops on 2026-11-13. A drop while a direction was held left Moonlight moving the character, and the drop cost a fight.
**Idea:** When `stadia.sh` sees the controller drop, send Moonlight a "nothing pressed" report so held buttons let go, then a Start press so the game pauses until the controller works again.
**Context for next agent:** Moonlight reads the controller from hidraw inside its jail (`/var/palm/jail/com.limelight.webos/dev`), and the dead device belongs to LG's HID host, so the reports must come from a gamepad of our own made through `/dev/uhid`. `tools/tv/stadia-bridge.py` already makes one (same IDs and report map, added to the jail); report ID 3, 10 bytes, rest is `[8,0,0,128,128,128,128,0,0,0]` (docs/research/spikes.md, "Bridge test"). Decide whether Moonlight treats it as the same player or a second controller, and which bit is Start.

## Native screensaver (from the 2026-11-24 review)

- The dark or light look (darkMode auto) is decided when the screensaver starts, so one that runs across 19:00 or 06:00 keeps the old look. Decide it per draw in `status_draw`.
- Lumen Native: in the Full guide, the subtitles mark is drawn over the first letters of the programme name ("This is BBC Three").
- Lumen Native: the first Down into the Live TV row drops frames (23 of 30, one of 159 ms) while the guide loads.
- Lumen Native: now the frame rate allows it, try tiles that squash together a little as they slide off screen on Up and Down.
- TV scripts: the web Quick Settings, `com.samrenfrew.lumen.quick`, is still installed and running beside Lumen Native's, holding memory. Uninstall it.
- Lumen Native: more animations now the frame rate allows them. Settings fades in but vanishes on Back; the Guide opens and closes at once; the Guide over Live TV could slide in from the left; a launched app could grow out of its tile.
- Lumen Native: a Liquid glass test screen, the look's values (`bend`, `fringe`, `bezel`, `liquid_blur`) on sliders over the home screen, so Sam can tune them with the remote. `nctl.mjs set` already changes them live from here.

## Lumen Native's Settings retires the web Lumen
**Origin:** 2026-11-25. Switching on opened LG's Apps store on "This page is not available. A2.46.SA" because the web Lumen was uninstalled while bootd still named it until the next restart.
**Idea:** When Lumen Native ships in the Channel, people coming from the web Lumen need the same clean switch `npm run deploy:native` now does with `home-setup.sh retire-web`. Settings could offer it once the TV scripts are installed.
**Context for next agent:** `retire-web` and its guard step are in `tools/tv/home-setup.sh`. The native app runs home-setup actions through `HOME_ACTIONS` in `native/lumen/src/root.rs`; add a `retireWeb` entry there.

## The TV's own screen when a Lumen app fails to open
**Origin:** 2026-11-27, Sam, while planning the single overlay app (`docs/plans/one-overlay.md`).
**Idea:** The TV scripts check that what they launched actually came up, and show the TV's default when it did not: LG Home if Lumen fails to start on Home or at power-on, LG's own Guide, gear menu or screensaver if a side app fails.
**Context for next agent:** The launches are in `tools/tv/watch.sh` (Home, LIST and GUIDE binds, the screensaver hand-over), `tools/tv/gear.sh` and the boot guard in `tools/tv/home-setup.sh`. `getForegroundAppInfo` and `running` (luna applicationManager) show whether an app is up; a native app logs "first frame shown" to `/tmp/lumen-native-<uid>/log`. Some fallback already exists: watch.sh does nothing for a side app that is not installed. A crash after install is the gap.

## A message when a Control Center setting changes
**Origin:** 2026-11-28, Sam, after seeing the new message drop in on the TV ("it looked cool").
**Idea:** Changing a setting like the picture mode, sound mode or sleep timer in Control Center shows a short message saying what it is now, for example "Picture mode: Vivid".
**Context for next agent:** Messages are `Home::toast` (`native/lumen/src/home.rs`), drawn by `native/lumen/src/message.rs`. Control Center only shows messages on failure today (`toast_later` in `native/lumen/src/control_center.rs`, next to each `Couldn't ...`). The success paths sit beside those calls. `node tools/tv/nctl.mjs toast <text>` shows one on a dev build.

## Hide LG's HDMI input banner
**Logged:** 2026-12-13
**Origin:** Sweep of 2026-12-13 (`docs/research/prior-art.md`), Glasshouse PR #1956.
**Idea:** When you switch to an HDMI input, LG shows a box with the input's name for a few seconds, and it can hold the remote's buttons for up to 5 s (Glasshouse #1812). Bind-mount a patched `InputBanner.qml` that keeps the box hidden after a switch. OK and Info still show it.
**Context for next agent:** The file on this TV is `/usr/palm/applications/com.webos.app.inputcommon/qml/UserInterfaceLayer/Containers/MainViewLayer/InputBanner/InputBanner.qml`. It has `onVisibleChanged: {` once and `isLaunchingBanner`, which is what Glasshouse's patch needs (`982ee60`, MIT). Sam has not said the banner bothers him: ask before building. Decide where the mount lives (boot hook beside `privacy.sh`) and how it is undone.

## Magic Remote pointer in Lumen Native and the overlay
**Logged:** 2026-12-13
**Origin:** Sweep of 2026-12-13, spaceXrace fork commit `96ffa0e`.
**Idea:** Point and click with the Magic Remote on Control Center, the menus, the Guide, Home and Settings, with the wheel to scroll.
**Context for next agent:** spaceXrace's diff is about 1,300 lines on an older copy of our `native/lumen/`. Take the cursor helper (`lumen_set_cursor_visible` in `webos_shell.c`, `SDL_webOSCursorVisibility` by `dlsym`, `SDL_ShowCursor` fallback) and the hit tests, not the whole diff. Lumen already reads mouse events at `native/lumen/src/main.rs:1598`. Also see lg-luma #313: keep pointer and OK presses from firing twice.

## Backlight does not flash to 100% before it is read
**Logged:** 2026-12-13
**Origin:** Sweep of 2026-12-13, spaceXrace commit `b1e0022`.
**Idea:** Hold the backlight as "not known yet" until the TV reports it, so a Left press before then does nothing instead of starting from a made-up 100%.
**Context for next agent:** First check whether Lumen's Control Center brightness has the flash at all. spaceXrace made the value an `Option<i32>`.

## Screen Off waits for the button to be let go
**Logged:** 2026-12-13
**Origin:** Sweep of 2026-12-13, spaceXrace commit `f83e2ef`.
**Idea:** Fire Screen Off in Control Center on key-up, after a short wait, so letting go of the button does not wake the screen again.
**Context for next agent:** Lumen's Screen Off is `native/lumen/src/control_center.rs:543`. Check whether the screen wakes after Screen Off today before changing it.

## Services switch could close every web app
**Logged:** 2026-12-13
**Origin:** Sweep of 2026-12-13, Glasshouse #2080 (webOS 11).
**Idea:** `privacy.sh` runs `systemctl daemon-reload` (`tools/tv/privacy.sh:196`, `:217`). On this TV `lsm-ready.service` restarts `webapp-mgr`, `booster` and `maliit-server` once `/tmp/boot-done` exists, and a reload after boot may set it off. Guard it with a drop-in in `/run/systemd/system/lsm-ready.service.d/` with `ConditionPathExists=!<flag>`, raising the flag around the reload.
**Context for next agent:** At the boot on 2026-12-13 the service did not run. First test: with a web app open, switch Services in Settings and see if it closes. If it does not, drop this entry.

## Screensaver over Live TV, and screensaver refused
**Logged:** 2026-12-13
**Origin:** Sweep of 2026-12-13, cleanyourtv-WebOS #338 and Glasshouse #2024.
**Idea:** Two screensaver edge cases seen elsewhere. LG's screensaver covering a playing Live TV stream (cleanyourtv closes it when `com.webos.media/getForegroundAppInfo` says `playing`). And LG's panel care (eplmanager) refusing the screensaver, after which Glasshouse asks again every 30 minutes.
**Context for next agent:** Check whether either happens on this TV with Lumen's screensaver before building anything.

## Hyperion capture uses about 40% of the processor
**Logged:** 2026-12-13
**Origin:** During the sweep on 2026-12-13, `top` on the TV showed load average 35, with `hyperion-webos` (piccap) at about 42% CPU and 60 minutes of CPU in under 3 hours of uptime.
**Idea:** See if a lower capture rate or size in PicCap keeps the lights right and frees the processor for Lumen.
**Context for next agent:** Not Lumen's code. It may explain slow frames or slow starts. Compare Lumen's boot line in `lumen.log` with Hyperion running and stopped.

## Lumen opens twice after power-on when it is the start app
**Logged:** 2026-12-17
**Origin:** issue 11, part 3 (LG G3, webOS 25). 3.2.1 fixed parts 1 and 2, the pointer.
**Idea:** With Lumen as the power-on app instead of the last input, opening an app or an HDMI input soon after power-on drops back to Lumen twice while the TV finishes starting up.
**Context for next agent:** Suspect the power-on launch or the Home takeover in `tools/tv/home-setup.sh` and `watch.sh` firing again as LG Home's own startup finishes. Ask the reporter for `/var/lib/homehook/lumen.log` across one power-on. Sam sees it on the 43UT too (2026-12-17): coming out of standby Lumen is already in front, then a few seconds later it loads again with the "Home, Loading..." splash. Test live on the TV whether it depends on Lumen being in front at power-off, and read `lumen.log` and the app manager's running list across one wake.
