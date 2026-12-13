# Prior art: other custom TV home screens (October and November 2026)

Research done on 2026-10-24. Star counts come from the GitHub API on that day. Feature claims come from each project's README. Nobody tested them on a TV.

## The wave

In October 2026 a project called cleanyourtv went viral. It removes ads from Android and Google TVs and adds an Apple TV-style home screen. Its author built it by driving Claude Code. It has about 28,800 stars. Many ports and copies followed, for Fire TV, LG webOS and Samsung Tizen.

- cleanyourtv: https://github.com/Gathin23/cleanyourtv
- Press coverage: https://decrypt.co/381456/vibe-coding-ads-out-smart-tvs-heres-how and https://www.androidauthority.com/android-tv-vibe-hacking-remove-ads-bloatware-3725338/

Samsung is a dead end for this kind of work. The cleanyourtv Samsung notes say a Tizen TV gives no shell and the Home button always opens Samsung Home: https://github.com/Gathin23/cleanyourtv/blob/main/docs/devices/samsung-tizen.md

## LG projects that matter to Lumen

| Project | Stars | Root | Notes |
|---|---|---|---|
| [lasharor/cleanyourtv-WebOS](https://github.com/lasharor/cleanyourtv-WebOS) | 80 | Yes | The closest twin. Tested on webOS 25. Live TV, notifications, voice. |
| [rudra-avatar/Hearth](https://github.com/rudra-avatar/Hearth) | 84 | Yes | Credits Claude for most of the code. TV input, LG logo switch. |
| [gprot42/webos-launch-home](https://github.com/gprot42/webos-launch-home) | 25 | Yes | Longest feature list. |
| [zzeppieri/webos-custom-home](https://github.com/zzeppieri/webos-custom-home) | 45 | Yes | Ambient clock, eARC guard. |
| [simbasjungles/free-my-tv](https://github.com/simbasjungles/free-my-tv) | 4,026 | No | Built with Claude Code. Google TV, LG and Tizen. |
| [ecklf/lg-luma](https://github.com/ecklf/lg-luma) | 62 | Yes | Native, not web. tvOS-inspired. |
| [mbsintegrations/LG-TV-HA-Home-Launcher](https://github.com/mbsintegrations/LG-TV-HA-Home-Launcher) | 35 | ? | Home Assistant tiles. |

## Features Lumen does not have yet

1. Settings backup and restore, to the TV and to USB. The backup survives a reinstall. (launch-home)
2. Number keys 1 to 9 open the dock tile at that position. (launch-home)
3. Hold OK on an app for a menu: move, hide, uninstall. (Hearth)
4. Picture notification cards. A local POST, for example from Home Assistant, shows a card with a photo over whatever is on screen. (cleanyourtv-WebOS)
5. Add the launcher as a TV input, so the TV starts on it as its last input. (Hearth)
6. A switch for LG's "Show LG logo when the TV starts" setting. (Hearth)
7. eARC audio guard. Keeps sound on the receiver when its eARC link comes up late at power-on. (webos-custom-home)
8. Clock, date and weather on the home screen, and an idle ambient clock. (Hearth, webos-custom-home, free-my-tv)
9. Voice on the Magic Remote Voice button, answered by a language model or Home Assistant Assist. (launch-home, cleanyourtv-WebOS)
10. A manager that checks each component and rolls it back if it fails to start, plus a clear "go back to LG Home" path. (cleanyourtv-WebOS, free-my-tv)
11. Apple aerial videos as a background or screensaver. (launch-home)
12. Home Assistant tiles: temperatures, switches, energy. (LG-TV-HA-Home-Launcher)

## Patterns across projects

- Reversibility is the selling point. The most popular projects lead with "one button to undo" and a restore script.
- Options that need root are greyed out with the reason shown, not hidden. (Hearth)
- The screensaver is the slot people fill with personal data: revenue, a 3D model of the home, SmartThings rooms, weather.
- A pasted prompt or AGENTS.md file is often the install method.

## From X and the issue trackers

Reddit could not be read: every route was blocked. X posts could not be opened, so these come from search snippets and the repos they link to.

- [OmkarK97/webos-vibehack](https://github.com/OmkarK97/webos-vibehack) (266 stars): the dock glows in the focused app's colour. Pressing Home twice within 3 seconds stays on LG Home, as an escape hatch.
- [NaveenDA/lg-webos-custom-home](https://github.com/NaveenDA/lg-webos-custom-home): built with Claude Code on webOS 9. Disables 18 ad and tracking packages by mounting empty folders over them, with a one-script undo.
- A Home Assistant community post shows a doorbell camera as an overlay on a rooted LG TV. It sends a series of JPEG frames from go2rtc, because older webOS browsers do not play MJPEG reliably: https://community.home-assistant.io/t/video-doorbell-snapshots-as-an-overlay-on-an-lg-webos-tv/1019201 (not read, snippet only)
- A Decrypt article tells how Claude told a user to turn on Developer Mode on a rooted TV. That wiped the Homebrew Channel, and root could not be restored: https://tech.yahoo.com/ai/claude/articles/vibe-coded-smart-tv-claude-175329213.html
- The [cleanyourtv-WebOS issues](https://github.com/lasharor/cleanyourtv-WebOS/issues) report it working on a 43UT7590 and a 65UT7000 with webOS 25.

## Upstream (ammar027/lumen-webos), since our fork point on 2026-10-11

- Native Home selection. Adding `"appCategory": ["home"]` to the app's manifest lets `setDefaultApp` make Lumen the TV's real Home app. The Home button then opens it with no watcher and no Input Hook. Tested on one 65UT8000 on webOS 25. Restore LG Home before removing Lumen. Steps: upstream `docs/native-home.md`.
- The rows slide with `transform`, not `top`. Ours already does this since the Down and Up work of 2026-10-23 (`app/src/theme/global.css:933`).
- A fix for webOS 25: a resting Magic Remote pointer made the rows jump back to the first row. The browser fires mouse-enter on whatever slides under a still pointer. The fix ignores a mouse-enter when the pointer has not moved. Upstream `tools/apply_pointerfix.py`.
- A startup gate: the page stays hidden behind a black splash until the app list, wallpaper and icons are ready, with an 8 second fallback.

## Open questions

- Reddit was not searched, and X replies were not read.
- Free My TV's LG build may have fewer features than its README lists.

## Hearth 2.0 (read 2026-11-01)

Hearth 2.0.0 and 2.0.1 came out on 2026-11-01. Read from the source at commit `ef81da3`, not tried on a TV. Hearth's reference TV is webOS 7.6; nothing below was tested by its authors on webOS 25 unless it says so.

### Home button without Input Hook

Hearth 2.0 does not have a new way to catch the Home key. It ships Input Hook's own files inside the app (`public/homehook/ezinject` and `libinputhookpp.so`, GPL-3.0, credited) and starts them itself from a boot link (`/var/lib/webosbrew/init.d/49-launcher-homekey` running `src/homehook/homehook.sh`). It injects the same library into the same processes (`lginput2`, `micomservice`, `tvservice` and others), uses the same marker (`/tmp/inputhook`) and the same key file (`/home/root/.config/lginputhook/keybinds.json`). If the Input Hook app has already injected in this boot, Hearth does nothing. *Map home button* listens for the Home key code (773, 774 or 125) and writes the mapping.

What it does better than the Input Hook app: at boot it polls for the input processes every 0.25 s for the first 10 s and injects each one as soon as it appears, with one retry if its log does not say `InputHook initialized` within 10 s. If Hearth is uninstalled, the boot link takes Hearth's entry out of `keybinds.json`, so Home never points at an app that is gone.

For Lumen: Sam already has Input Hook, and the hook is the same code, so bundling it gains nothing on this TV. It would only help someone installing Lumen fresh, and it puts a GPL-3.0 binary in an MIT release. The early-inject loop is the only part worth a look, and only if Home is found to do nothing for a while after a boot.

### Opening an app when the TV is switched on

This is the useful one. When webOS powers on, `bootd` picks the first app from `firstAppByPowerOnReason` in `/etc/palm/bootd.json`. That table is how the Netflix button switches the TV on into Netflix. For the power button (`remoteKey`), the TV's own button (`localKey`) and a cold start (`micomPower`) it has no app, so the TV opens the last input. `bootd` reads `/var/luna/preferences/bootd.json` instead of its own file when that exists. Hearth writes a copy of LG's file there with those three reasons set to Hearth (optionally also `wakeOnWiFi` and `wakeOnLan`). Code: `src/lib/poweroncmd.ts`, `src/poweron/guard.sh`, `src/poweron/README.md`.

- The app opens behind LG's start-up cover (`coverUI`), as Netflix does, so Live TV is not drawn first. Claimed in the README; the PR was tested on a webOS 4.5 TV.
- Nothing runs in the background. It takes effect after one full restart, since `bootd` reads the file only when it starts.
- Hearth checks support before offering it: `grep -q /var/luna/preferences/bootd.json /usr/sbin/bootd` and `grep -q firstAppByPowerOnReason /etc/palm/bootd.json`.
- A boot check (`45-launcher-poweron`) removes the copy if the app is uninstalled, or if a firmware update changed LG's file, so an old copy never hides a new one. The write is done aside, read back, then moved into place after `sync`.
- Undo: `rm -f /var/luna/preferences/bootd.json` and reboot.
- Hearth dropped *Add the launcher as a TV input* (`eim/addDevice`) in favour of this, and removes the old input once.

For Lumen: this goes after the "Cold start after a reboot" item in `PLAN.md`. Lumen is a TV input today and `watch.sh` opens Lumen after a wake, but both act after the TV has already picked Live TV, which is why Live TV showed for 10 to 15 s. If `bootd` on webOS 25 honours the copy, Lumen would be the first app the TV opens, and the input and the wake launch could go. Two checks on the TV first, both read-only: the two greps above, and `cat /etc/palm/bootd.json` to see which reasons this TV's table has. Also unknown: whether waking from standby (not a cold boot) goes through `bootd` at all on this TV. If it does not, the `watch.sh` wake launch stays for that case.

### Hearth as the TV's Home app

*Set Hearth as the TV's Home app* writes Hearth's id to the system setting `general.defaultApps.home` through the root shell (an app's own call is refused). Hearth's notes say it worked on webOS 4.5 and not on 7.6, but its compatibility table has an LG G5 on webOS 26 (11.2) where it worked, and Back out of an app went to Hearth. Upstream reported the same method working on a 65UT8000 on webOS 25. A boot check (`46-launcher-homeapp`) puts LG Home back if the app is uninstalled. Code: `src/homeapp/`, `src/lib/homeappcmd.ts`.

For Lumen: this is the Native Home item in `PLAN.md`, now with two more reports that it works on new firmware, and the G5 report says it covers Back out of an app. That is the Exit and app-close problem in "Open on the TV". Worth doing next. The uninstall guard is worth copying.

### Reassigning remote buttons without Input Hook

webOS runs every remote key through a chain of JavaScript key filters inside `surface-manager`, set in configd as `com.webos.surfacemanager.keyFilters`. LG's Netflix and Prime Video buttons are handled there. Hearth puts its own filter (`src/remap/keyfilter.js`) at the front of the chain with `setConfigs` and `"volatile": true`, so it lives in memory only and a restart undoes it. The filter reads its map from a configd key it subscribes to, so a change applies at once. It never takes Home, arrows, OK, Back, Exit, power, volume, channels or numbers. Tested on webOS 4.5 only. Code: `src/remap/`.

For Lumen: Input Hook can already map any key, so this is not needed for Sam. It does have a "press a button" capture mode that tells the launcher which key name a button sends, which would answer the colour-button spike quickly.

### Smaller things

- Keep Hearth ready: bind-mounts a changed copy of memchute's keep list and restarts `memchute`. Lumen already does this through configd (`docs/keep-alive.md`), which survives a reboot without a mount.
- LG preloads: uses configd `supportAppList` plus `setPreloadPolicy` at each boot. Lumen found `supportAppList` ignored on this TV and edits `allowedApps` in the preload manager's file instead.
- Screen saver: bind-mounts its own QML over the screen saver app's QML file. On webOS 10 and later the stock saver is a Flutter app, so it mounts a whole changed app folder and uses `blockSystemApp` and `releaseBlockSystemApp`; untested there. Lumen's watcher approach is fine for now.
- Favourites row (hold OK, *Add to favourites*), order by last opened, and the home row looping from the last app to the first.
- Every root script has an uninstall guard: at boot, if the app is gone, it undoes its own change and deletes its boot link. Lumen's `watch.sh` goes quiet when no Lumen build is installed, but `60-homehook` and the watcher stay.
- A compatibility report issue form that fills a tested-TVs table.

## Other projects since 2026-10-24 (read 2026-11-01)

Read from each repo's source by an agent; "claim" means it is only in a README or doc. Star counts are from 2026-11-01. Nothing here was tried on this TV.

No change: gprot42/webos-launch-home, zzeppieri/webos-custom-home, OmkarK97/webos-vibehack, NaveenDA/lg-webos-custom-home, and upstream ammar027/lumen-webos (last commit Release 1.1.4 on 2026-10-24: a wake tool and clearing LG's update banner).

### The webOS 10 Home takeover

Three rooted projects now replace LG Home on webOS 10 (webOS 25) the same way, and say Home, Back out of the last app and wake all open the launcher with no Input Hook:

1. Bind-mount a staged app over `/usr/palm/applications/com.webos.app.home`, with `appCategory: ["home"]` in its manifest. Glasshouse's code says that without `appCategory` the Home key does nothing on webOS 10 (G5, 10.3.1).
2. Make the app manager read it again with `applicationManager/blockSystemApp` then `releaseBlockSystemApp` (webOS 11 needs `forceBlockSystemApp`). No restart of the app manager.
3. Stop LG's own Home process (`flutter-client -i com.webos.app.home`).

- [rorygallagher2024/glasshouse](https://github.com/rorygallagher2024/glasshouse) (1,579 stars, MIT). New to us, and the source Hearth borrows from. Code: `server/lib/home-takeover.js`, `server/lib/samrescan.js`, boot hook `server/50-tvweb.sh` (sends `releaseBlockSystemApp` first at every boot, so a block cut short never leaves Home blocked). Its tested-TVs list has a **50UT81006LA on 10.2.1 (33.22.56)**, a sibling of this TV, marked "Partial: blocking works; some settings reported not to apply".
- [ecklf/lg-luma](https://github.com/ecklf/lg-luma) (276 stars): the same sequence in `tv/home.sh`, boot hook `64-luma-home`. Claim: confirmed on a B5, C2, C4, NANO77 and UT8050 on webOS 25. Its issue #145/#146: the app manager may not relaunch a Home app that is already in front, so the launcher handles Home itself in that state.
- [rawinek/webos-homebar](https://github.com/rawinek/webos-homebar) (42 stars): the same, with a QML app (claim, tested on a B4, 10.3).
- [lasharor/cleanyourtv-WebOS](https://github.com/lasharor/cleanyourtv-WebOS) (373 stars, v1.6.0 to v1.6.12): mounts over LG Home where it is a Flutter or web app (webOS 24 and newer), but restarts the app manager instead of block and release. Claims webOS 25 on an OLED65G26LA (10.2.2), a 43UT7590PUA and a 65UT7000PUA (10.3.2). One user's C3 still showed LG Home for a few seconds after a full restart.

For Lumen: this is a third way to make Home open Lumen, beside Input Hook and `setDefaultApp`. It covers Exit and Back out of an app, which Input Hook does not. It is also the most invasive (a mount over a system app, redone at every boot). Try `setDefaultApp` first, since it is one setting and easy to undo; use the mount only if that does not cover Exit on this TV.

### Wake and power-on

- Glasshouse (`server/lib/home.js`) sets LG's `homeAutoLaunch` setting off (keeping the old value), and after a wake waits 4.5 s for the TV to bring back its last input before opening Home, then opens it once more if the input comes back. Lumen's `watch.sh` retries every 0.5 s for 30 s instead.
- Glasshouse re-sends `setPreloadPolicy` at every switch-on, because on a C5 (10.3) the preload manager turned every app back on at each switch-on.
- [chiotas/lightkeeper](https://github.com/chiotas/lightkeeper) (79 stars) adds the launcher as a TV input with `eim/addDevice`, as Lumen does. Tested on webOS 6.5 only.

### Other ideas worth a look

- Live preview of the focused input or channel (Glasshouse #1104): HDMI plays as `ext://hdmi:N`, a channel through `service/webos-broadcast-preview` without changing the last channel. Tested on a G3.
- Fall back to LG Home when a wake or boot open shows nothing (Glasshouse #1044).
- Glasshouse #966: LG Input Hook stops surface-manager key filters from working. Matters if Lumen ever uses a key filter beside Input Hook.
- cleanyourtv-WebOS: Back on Home lists running apps with Close all; a full power off button.
- lg-luma #91: let LG's screen saver start; #119: files written while running as root Home keep the app's owner.
- free-my-tv (5,639 stars, no root on LG): a light mode on TVs with under 1 to 2 GB, from `navigator.deviceMemory`.

## Forks of Lumen (read 2026-11-02)

There are 32 forks across this repo and ammar027's. About ten have commits of their own. Most of those make Lumen run on an older TV, so their speed fixes do not apply to this one (Chromium 120): codefarm-eu (webOS 4, an LG C8), hmahesh007, xcv58 and nghoang1288 (webOS 5), and juanrusch (webOS 6). Nothing here was tried on this TV.

Taken into Lumen on 2026-11-02 (see Verify in `docs/plans/PLAN.md`):

- quangtdev: night dimming as a black sheet, not opacity, and a 150 ms head start before a wallpaper fade. They found that opacity on `#wpimage` made the GPU blend both pictures on every frame of a fade, and the fade stalled.
- juanrusch: app names without the store tagline, and a long dock name ends in "…".

Built our own way:

- quangtdev's night backlight in `watch.sh`: it reads the backlight as it is, so it can save the screensaver's dimmed level as the "day" level. Lumen's Settings > Brightness instead keeps the schedule in Lumen and holds the backlight back while the screensaver shows.
- codefarm-eu's screensaver over an app: a key goes back to the paused app. Lumen passes the app in the launch parameters. codefarm-eu later moved this into its overlay bar, which hints that some apps lose their place when they are opened again.

Worth watching:

- codefarm-eu/lumen-webos is the most active fork. It has the Lumen bar (a second app: a dock drawn over the app you are watching), home screen edit mode, a screensaver that moves the clock to stop burn-in, one watcher at a time (a lock in `/tmp`), and watchers started without inherited file descriptors (`60-homehook`). Its newest commits are many small fixes to the bar's icon copying, so the bar is not settled yet.
- Pierregvx (branch `films-series`): a films and series section, AI picks and a player inside Lumen, in one large commit.
- ayushcody (branch `pr/dev-mode-icons`): Lumen on a TV that is not rooted (Dev Mode), and Lucide icons for LG's own apps. Its PR here was closed.
- quangtdev: Vietnamese, and a boot hook that stubs LG's ad and log services (Lumen's `privacy.sh` does the same job differently).

## Check-in 2026-11-05 (commits since 2026-11-01)

Read from commit subjects and messages only, not source. Nothing here was tried on a TV.

No new commits: gprot42/webos-launch-home, zzeppieri/webos-custom-home, OmkarK97/webos-vibehack, free-my-tv, and upstream ammar027/lumen-webos. ecklf/lg-luma has one commit (a preview image).

### Worth trying

- **Live preview of the focused input or channel.** Shipped in Glasshouse 0.137.0 (#1104, with a TV tile in #1066). HDMI plays as `ext://hdmi:N`; a channel plays through `service/webos-broadcast-preview`. Tested on a G3 only. Needs a check that Live TV preview works on this TV (webOS 25). Try it live over DevTools before any build.
- **`spinnerOnLaunch: false`.** cleanyourtv-WebOS set it, with `noSplashOnLaunch`, on its manager app to stop LG's grey splash and spinner (#131, checked on a real TV). Lumen's `app/public/appinfo.json` has `noSplashOnLaunch` but no `spinnerOnLaunch`. One line. Also check any separate Lumen app for the same flash.

### Worth a look, not urgent

- **Homebar 0.19.5 to 0.19.7** (rawinek/webos-homebar): after a wake from standby it sends one HOME; a held BACK closes it as System HOME; Inputs page with USB drives. webOS 11 on a G5, so only loosely relevant, but it matches the Exit and wake behaviour still to verify.
- **cleanyourtv-WebOS add-ons** (v1.6.14, then add-on work on 2026-11-03): wallpaper photo sources and cards (Unsplash, Immich, weather forecast, prayer times) supplied as downloadable add-ons. Lumen already has Immich; the plug-in idea is the only part that might fit.
- **Ad blocker hosts** (Glasshouse #1111): `elastic.lgwebostv.com` (Content Store request logs) and `rdx2.nextlgsdp.com` (sdx report upload on webOS 10). Compare with `privacy.sh`'s list and add any that are missing.

### Skip

- Glasshouse wallpaper Darkening and Pure white theme (cosmetic), and Homebar's Inputs page (Lumen has inputs).
- New small repos since 2026-11-01 (a Chromium port, a no-root launcher, a Turkish widget launcher): nothing relevant.

## Aerial screensaver (aabytt/custom-screensaver-aerial, read 2026-11-13 at 38871c8)

It does not answer LG's screensaver. It becomes it. On webOS 25 and 26 LG's screensaver (`com.webos.app.screensaver`) is a Flutter app. `assets/apply.sh` bind-mounts the app's own `assets/` folder over `/usr/palm/applications/com.webos.app.screensaver`. That folder holds a web app with LG's id, `"defaultWindowType": "screenSaver"` and `"noSplashOnLaunch": true`. `tvpower` then launches it on its normal timer, so nothing races LG's screensaver.

- The app manager caches each `appinfo.json`. To make it read the mounted one without a restart (a restart closes every app), the script calls `blockSystemApp` then `releaseBlockSystemApp` on the id (`forceBlockSystemApp: false` where the schema needs it). If that fails, it unmounts and keeps LG's.
- The page calls `com.webos.service.screenmanager/setScreenSaverMode` (manual) each time it starts, because the TV ends a screensaver that shows full-screen video. The mode lives in memory only.
- Some TVs launch LG's video ads screensaver (`com.webos.app.videoads`) instead. A copy of the same web app, with that id, is mounted over it too.
- A paused video in another app keeps its hardware decoder. When an app holds one, Aerial shows a clock in place of video, so the app can still resume.
- Any system notification ends the screensaver. Aerial switches notifications off while each video starts, and a watcher switches them back on.
- A key ends it with `window.close()`. The app under it stays in front.
- The mount is redone at boot from a hook in `/var/lib/webosbrew/init.d`. MIT licence.

For Lumen Screensaver: this removes the hand-over from `watch.sh` (LG's screensaver showing, then the app, then ours), which is what Sam saw on 2026-11-13 over Plex.

## Sweep of 2026-11-19

Read by four agents from commit messages, docs and some source; nothing was tried on this TV. Each item says whether Lumen already has it. Repos with no activity of note: gprot42/webos-launch-home, zzeppieri/webos-custom-home, OmkarK97/webos-vibehack, NaveenDA/lg-webos-custom-home, mbsintegrations/LG-TV-HA-Home-Launcher, chiotas/lightkeeper (webOS 3 and 4 work only).

### Worth doing

- **Up and Down repaint every tile** (Pierregvx fork, `34e7ddd`, 2026-11-12). `--lower-shift` is set on `.rows` at each Up and Down (`Home.tsx:486`). An inherited custom property changes the style of every tile and the glass bar under it, so they all repaint. The fix is one rule in `app/src/theme/home.css`: `@property --lower-shift { syntax: '<length>'; inherits: false; initial-value: 300px; }`. Pierregvx's fork carries our docs and names the same TV model; its `docs/research/frame-rate.md` measures GPU raster per Down 497 to 188 ms and slide frames 5 to 28. juanrusch (`109af98`, webOS 6) found the same cause and dropped the variable. Lumen does not have the fix. Measured live on this TV on 2026-11-19 (`updown.mjs`, 8 pairs each, the rule injected over DevTools): between the dock and the grid, style and layout on Down fell from 36 to 17 ms and GPU raster from 231 to 210 ms, but a slide still drew about 3 frames. Between the two lower rows nothing changed: raster was already about 30 ms and 8 frames a slide. So the fix is small here; the 3-frame Down from the dock has another cause.
- **Block `nsu.lge.com`** (upstream ammar027 `ffe1805`). An LG update server that the Homebrew Channel's update block misses. Lumen's `privacy.sh` and `hosts-extra` do not list it.
- **Screensaver and power-off** (cleanyourtv-WebOS `86b4eb0`, `36417f9`, tested on a 65UR91006LB, webOS 25). Switching the TV off while their mounted screensaver showed stalled until the page closed itself on `visibilitychange`. Lumen Screensaver (`app/src/saver/main.tsx`) listens for no `visibilitychange`. It already has `noSplashOnLaunch` and `spinnerOnLaunch: false`.

### Worth checking on the TV

- **The screensaver ending itself a few seconds in** (Glasshouse `8cc0a24`, G3 on 10.3). Even in manual mode, `tvpower` ended the saver 2.4 to 2.6 s after it opened. Glasshouse launches it again if it ends within 6 s with no key. Lumen Screensaver was seen ending itself unseen over Lumen's own screensaver (PLAN.md Verify); this may be the same thing. Aerial's `setScreenSaverMode` manual call is still "to try later" in `docs/plans/side-apps.md`.
- **A notification ends the screensaver** (Aerial, webOS 25 and 26). Aerial turns notifications off while each video starts, with a watcher that turns them back on, since the off state survives a Quick Start power-off. Lumen's Stadia popup and toasts may end Lumen Screensaver. Do not copy the off switch without the watcher.
- **Home pressed to end the screensaver opens nothing** (Glasshouse `59d4f72`, B4 on 10.3.2). `tvpowerd` sees the key 170 ms after the button. Glasshouse ignores Home while the saver shows and for 1 s after.
- **LG Home preloaded over a playing app** (Glasshouse `e59afe7`, `b5e65af`, B4 on 10.3.2). With little free memory during a 4K stream, the preload manager launched `com.webos.app.home` three times in 90 s, and the third closed the playing app. With Quick Start+ off, every switch-on turns all preloading back on. Adds to the backlog item on LG Home's preload. Check that Lumen's `allowedApps` edit survives a cold boot.
- **A wake from standby goes through bootd** (Glasshouse `46e39b0`, C4 on 10.3.1). After a reboot, a wake from Suspend opened Home 1.1 s in with no input. Lumen already maps `wakeOnLan` and `wakeOnWiFi` (`home-setup.sh:50`), so this backs the Wake-on-LAN check still open in PLAN.md. A magic packet must go to the broadcast address, not the TV's IP.

### Already in Lumen, or not for this TV

- The bootd power-on copy, the Home takeover by mount with block then release, and the power-state subscription (`resume.sh`) are all in Lumen.
- Glasshouse found some TVs (G3 on 8.4, C2 on 9.2.2) with `blockSystemApp` but no release, which left LG Home blocked until a reboot. Lumen checks for the block schema only. Not seen on webOS 25.
- cleanyourtv-WebOS now forces the app manager to reread apps by switching the UI language and back (`a5e7aef`, webOS 24), because restarting the app manager blanks HDMI for about 10 s. Only a fallback if block and release ever fail here.
- cleanyourtv-WebOS issues #122 and #263 (webOS 25): black video or black HDMI after an app manager restart. Lumen does not restart it.
- lg-luma: a cached "lifecycle failed" marker for a manifest Home app went stale across updates (`9664872`). Matters only if Lumen's Home takeover ever caches such a fallback.
- Pierregvx's live preview finding (each tune makes the TV write guide data, 140% CPU) led to a 600 ms dwell. Lumen already has `dwell: 600` (`LivePreview.tsx:9`).
- Hearth 2.2.0 closes inherited file descriptors in its helpers (`fdclean`). Lumen's `60-homehook` uses `setsid nohup` with stdio redirected, from a boot hook, not a Homebrew service; low risk.
- upstream `6159e4f`, `27dbf33`: the wake no longer pushes Lumen over an app you opened. Lumen's `opened_by_hand` (2026-11-10) does the same job.

### Small ideas

- A "Refresh app icons" button in Settings, and weather place search by city name (braunglasrakete fork).
- Colour keys call a Home Assistant webhook (codefarm-eu fork).
- Hold Back for recent apps (lg-luma `a2acb54`).
- Log which app was in front when the screensaver started (Hearth #48), for the saver trials.
- New projects: RealRayTan/clean-webos-launcher (webOS 25 on a C5; commits on HDMI focus at boot and a long-press Home deadlock, not read), funnymataleao/luma-webos-launcher (native Rust, webOS 6).

## Sweep of 2026-12-01

Read by five Sonnet agents from the GitHub API, commit messages, PR bodies and some source (cloned and read for the native projects). Reddit, X, YouTube and Discord could not be reached. Nothing was tried on this TV. Star counts are from 2026-12-01.

### Who else has gone native

Several projects now draw natively with Rust, SDL2 and GLES, as Lumen Native does. All the measured ones run on Mali GPUs; none documents a PowerVR TV like this one. None has a native overlay or screensaver: the only overlay over a playing app is Homebar's QML.

- **[ecklf/lg-luma](https://github.com/ecklf/lg-luma)** (461 stars, v3.14.0, read in source). The closest twin. Rust with its own pinned SDL-webOS 2.30.12 (the NDK's SDL is a link stub), hand-written GLES2 shaders, and `libluna-service2` bound directly (`src/luna.rs`). Takes over Home by the same mount and block-and-release as Lumen. Things it learned:
  - `SDL_VIDEO_ALLOW_SCREENSAVER=1`, because SDL-webOS otherwise answers tvpower's screensaver request with "suspend" and LG's screensaver never starts while the app is in front.
  - A second `LSRegister` of the same service name gave a black screen (`9f7da39`); it reuses SDL's connection.
  - `EGL_KHR_partial_update` or `EGL_EXT_buffer_age` to redraw only what changed (`src/egl_damage.rs`); decoded images cached between launches (`d8a1c7a`); image decoding on worker threads during startup (`src/preload.rs`).
  - If a Home relaunch gains no focus in 3 s, it writes a version-stamped "lifecycle failed" marker and falls back to restart per press (`9664872`).
  - A Home launch with `preload` starts hidden (`a137e43`); before that it threw a user out of Jellyfin eight times in two hours.
  - Issue #413 / PR #414 (C4, 10.3.1): a manifest with `nativeLifeCycleInterfaceVersion: 2` but a `registerNativeApp` (v1) call made SAM restart the app on every Home press (1.2 s instead of 0.16 s). Lumen calls `registerApp`, which matches its v2 manifest, so it is not affected.
- **[Mokto/tvlauncher](https://github.com/Mokto/tvlauncher)** (31 stars, new, GPL-3.0, C1 on webOS 6.5.3). Rust and SDL2. Signal handlers log each crash with async-signal-safe calls (`src/lifecycle.rs`), and a watchdog in `takeover.sh` gives LG Home back after three crashes in a minute. Video plays in a separate process so a decoder crash never takes Home down. Cached rows stay on screen when the media server sleeps.
- **[YashwanthKamireddi/lg-lounge](https://github.com/YashwanthKamireddi/lg-lounge)** (1 star, new, webOS 22 daily; webOS 25 claim only). Rust and GLES2 through SDL2. Claims: writes its id into `/var/lib/eim/lastinput` (`physicalLastSourceAppId`) so a cold boot opens Home rather than an input; cached shader binaries (`GL_OES_get_program_binary`); ASTC artwork; textures freed while another app is in front; headless render tests with memory budgets.
- **[g8row/lg-nativelauncher](https://github.com/g8row/lg-nativelauncher)** (new, GPL-3.0, C5 on 10.3.1). Rust and C on GLES2. Claims 115 to 120 fps on Home and 0 fps idle. Every shape is a signed-distance-field quad, only the focused tile casts a shadow, and a noise dither stops dark gradients banding.
- **[justmaaarco/aerial-home-webos](https://github.com/justmaaarco/aerial-home-webos)** (`native/`, B4 on 9.2.4). Rust and SDL2 with a hardware video wallpaper in an exported window. 275 ms to first frame, 23 MB RSS. Fixed a hidden window that busy-polled with a zero SDL wait.
- **[plxnative/plx-native](https://github.com/plxnative/plx-native)** (1.3k stars, a Plex client). Its `docs/egl-partial-update-and-damage.md` is the best GPU write-up found: a declared damage region cut GPU cycles by 93% on a Mali-T820. `SDL_MinimizeWindow` reaches `wl_webos_shell_surface` `set_state` minimised, the only native "hide my window" route found.
- **[rawinek/webos-homebar](https://github.com/rawinek/webos-homebar)** (64 stars, QML). The overlay pattern: `keepAlive`, launched with `preload` and `quiet: true` so nothing flashes over the picture, and a `/proc` watcher that restarts it hidden when the system kills it for memory.
- **Pierregvx's fork of Lumen** rewrote `main` on 2026-11-30 into a Rust/SDL `native/lumen/` built on our 3.1.0. Its native player spike (`docs/plans/native-films.md`, this TV model, webOS 25) drives `com.webos.media` from a second luna handle named `com.webos.media.client.<anything>` over an exported SDL window: 4K DV first frame in 1.5 s, seeks 0.24 to 0.35 s, start position exact, `kill -9` cleaned up by the TV, 25 MB RSS. Audio track order differs from Jellyfin's (map by language), PGS subtitles are not listed, and DV profiles 7 and 8 both report HDR10.
- **spaceXrace's fork** builds our `native/` and publishes its own Channel releases. Its Control Center sound picker polls `soundOutput` until the TV settles (`3f96662`), because the first reads after a switch still show the TV speaker. It also clears `isLastSoundOutBluetooth` in `/var/lib/bluetooth-audio/paired_audio_device_list.json` to stop the "reconnect Bluetooth device?" prompt at boot.

On Android TV and Fire TV nothing native stands out; the cleanyourtv family is web and scripts. Tizen still allows no Home replacement.

### Worth doing for Lumen Native

- **Crash fallback to LG Home.** Built 2026-12-01: see "When Lumen keeps closing" in `docs/home-and-power-on.md`.
- **`SDL_VIDEO_ALLOW_SCREENSAVER`.** Not needed. The hint belongs to the SDL-webOS port lg-luma ships; Lumen uses the TV's SDL 2.0.14, and the TV's screensaver already starts over Lumen Native (`homehook.log`, 2026-12-01 02:48).
- **Partial redraw.** The TV's `libEGL` (Mesa with the PVR driver) has `EGL_KHR_partial_update`, `EGL_EXT_buffer_age` and `swap_buffers_with_damage`; whether they are offered on the Wayland surface is still to be read with `eglQueryString`. Lumen Native already draws nothing while still, so this would only help frames during a move, and only if those frames are slow.
- **Overlay kept warm.** Homebar's `preload` plus `quiet: true` plus `/proc` watcher, for the Dock's start time. The open problem in `docs/plans/one-overlay.md` is a hidden window still taking the remote's keys; plx-native's minimised state through `wl_webos_shell_surface` `set_state` is the route to try, and Lumen already calls `set_state` (`webos_shell.c`).
- **Block `nsu.lge.com`.** Still missing from `privacy.sh` (first noted 2026-11-19).

### Worth checking on the TV

- **Power-off turns into a reboot** (cleanyourtv-WebOS #302, B2 on 10.3.2, open). With the mount over LG Home, remote power-off logged `tvpowerd ... PowerOffReason rebootByFault`, so every switch-on was a cold boot. Standby worked with the takeover off. Read `tvpowerd` in the log after a power-off here.
- **The webOS 26 update prompt** (Glasshouse #1854, C2 on webOS 25). The hosts block does not stop it: the DNS proxy ignores `/etc/hosts` and `/usr/sbin/update` uses fixed IPs. Proposed fix: a stub mounted over `/usr/sbin/update`. Homebrew Channel v0.8.0 (2026-11-24) adds a "block system updates" setting, but #288 says it is not applied at boot yet.
- **Do not upgrade the Homebrew Channel on this TV yet.** #286 (does 0.7.3 to 0.8.0 keep root on 10.3.1?) and #290 (boot persistence missing on webOS 26) are unanswered.
- **The input banner holds remote keys for 5 s** after an HDMI switch (Glasshouse `d0200b5`, #1812). Glasshouse sends Back after 2 s to close it. May matter for Lumen's Inputs.

### Root and the wider scene

- LG closed the jsserver hole SlopBro used on webOS 10 and 11 firmware from about 2026-10-10. A rooted TV is not affected, but a firmware update could cost root, so keep updates blocked.
- [slatinsky/manifestbro](https://github.com/slatinsky/manifestbro) (2026-11-27) roots through `com.webos.service.bus/addManifestsDir`. Claims webOS 5.3 to 11.2, confirmed on a webOS 26 B6. A route back if root is ever lost; webOS 25 is in range but unconfirmed.
- [webosbrew/home-chooser](https://github.com/webosbrew/home-chooser) (v0.3.0) is the official picker between installed apps that declare `appCategory: ["home"]`, and restores LG Home when a launcher is removed. lg-luma now defers to it. Lumen's own mount and Chooser must not both run.
- cleanyourtv is at about 62,300 stars and has become a model database with themes and add-ons; free-my-tv at 6,850. No legal or platform pushback reported anywhere.

### Small ideas and new players

- [Razdva122/clean-your-tv-lg-webos](https://github.com/Razdva122/clean-your-tv-lg-webos) (484 stars, no root, web): Classic, Liquid Glass and Ribbon themes.
- [ratelimits/atlauncher](https://github.com/ratelimits/atlauncher) (QML, 58 fps on a webOS 25 UR8000): a "Restart into LG Home" item that comes back afterwards.
- [ihtisham1211/native-tv](https://github.com/ihtisham1211/native-tv) (52 stars, Glasshouse-derived despite the name): MQTT bridge to Home Assistant, LG's sleep timer.
- The HDMI "No Signal" screen as a slot for photos or Aerial video (calscoo/webos-custom-screens, FrAcTi0N/webos-aerial-nosignal).
- lg-luma `4d30020`: hover suppressed for 750 ms after Home comes back, so a resting pointer does not move focus.
- cleanyourtv-WebOS `7d8cad9`: an idle timer that kept running while hidden dimmed the cards before wake; reset it on show.
- braunglasrakete `a226069`: Down on the second row moved into an unseen third row.
- Not for Lumen: codefarm-eu's firewall on port 9998 would also cut off our own DevTools tools.

## Sweep of 2026-12-13

Read by four Sonnet agents from the GitHub API, issue and PR bodies and commit messages. Little source was read. Reddit, X and Discord were not searched. The local checks below were done on this TV over SSH on 2026-12-13. Star counts are from 2026-12-13: Glasshouse 2,645, lg-luma 505, cleanyourtv-WebOS 615, Hearth 436.

### Worth doing

- **Hide LG's HDMI launch banner** (Glasshouse PR #1956, merged, `982ee60`, webOS 9+). It bind-mounts a patched `com.webos.app.inputcommon` `InputBanner.qml` with `opacity: 0` while `isLaunchingBanner` is set. The OK and Info banners still show. The patch applies only where the file has `onVisibleChanged: {` once. **Checked on this TV:** that line is in the file once, and `isLaunchingBanner` is there. This is a cleaner fix than sending Back to close the banner (Glasshouse #1812, sweep of 2026-12-01).
- **Remote pointer in Lumen Native** (spaceXrace `96ffa0e`). Hover, click and wheel work on Control Center, the menus, the Guide, Home and Settings. The cursor is hidden through `SDL_webOSCursorVisibility`, looked up with `dlsym`, with `SDL_ShowCursor` as the fallback. Lumen reads mouse events (`native/lumen/src/main.rs:1598`), but the overlay is remote-key only. Port the cursor helper and hit tests only, not the whole diff, which is about 1,300 lines.
- **Backlight before it is read** (spaceXrace `b1e0022`). The backlight value is empty until the TV gives it, so a Left press no longer makes up 100% and flashes the screen.
- **Screen Off on button release** (spaceXrace `f83e2ef`). Screen Off fires on key-up, after a short wait, so the key-up does not wake the screen again.

### Worth checking on the TV

- **`daemon-reload` restarts the web app manager** (Glasshouse #2080, webOS 11). On this TV, `lsm-ready.service` stops and starts `webapp-mgr`, `booster` and `maliit-server`. Its condition is `/tmp/boot-done`, and `lsm-ready.path` exists. `privacy.sh` runs `systemctl daemon-reload` at boot and when Services is switched on or off (`tools/tv/privacy.sh:196`, `:217`). At this boot the service did not run (`inactive`, condition failed at boot). A switch in Settings after boot-done could still set it off. Glasshouse's fix is a drop-in at `/run/systemd/system/lsm-ready.service.d/` with `ConditionPathExists=!<flag>`, with the flag raised around the reload.
- **No screensaver over Live TV** (cleanyourtv-WebOS #338, G2 on webOS 11). LG's screensaver covered a playing stream while the sound went on. Every 5 s it checks `com.webos.media/getForegroundAppInfo` for `playing` and closes the saver.
- **Screensaver refused by panel care** (Glasshouse #2024, B4 on 10.3.2). eplmanager can refuse the screensaver. Glasshouse now asks again every 30 minutes, not never while that app stays in front.
- **Restarting `sam` leaves video black** (Hearth #68, webOS 7.6). After `systemctl kill -s 9 sam.service` at boot, `videooutputd` and `umediaserver` stop following the foreground app, so streams play sound with a black picture. The reporter's fix is to restart both after `sam`. Lumen's scripts do not restart `sam` today.
- **Higher-version Home copy for early boot** (Glasshouse #2046, #2062, G4 on 11.2). A copy of the Home app at version 99.0.0 in `/media/system/apps/usr/palm/applications/` makes SAM open it first at boot, so LG Home does not flash. While it is in use, SAM refuses block and release. Untested on webOS 10.
- **Boot cover and QuickStart+** (lg-luma #449, open). They removed their boot logo because it alternated with LG's boot screen and showed unexpectedly under QuickStart+.

### Not a problem here

- **setPreloadPolicy file-descriptor leak** (Glasshouse #2018, G4 on 10.3.1). Sending it every minute in standby leaked sockets until faultmanager rebooted the TV. Lumen does not send `setPreloadPolicy` from any script or code.
- **Fallback to LG Home while an LG alert covers Home** (Glasshouse #2039). Lumen's crash watch counts Lumen's starts (`native/lumen/src/util.rs:23`) and does not watch a heartbeat, so an alert cannot set it off.
- **Power-off turns into a reboot** (cleanyourtv-WebOS #302, from the sweep of 2026-12-01). They traced it to copies of the Home mount in other mount namespaces on kernels with CRIU, which they now unmount (`3112702`). This TV has no `criu_enabled`, and `tvpowerd` logged `PowerOffReason` `quickStart` and `channelUpdate` on 12 and 13 December, with no `rebootByFault`.

### Root and firmware

- Homebrew Channel is still at v0.8.0. Its "block system updates" setting is still not applied at boot (#288, fix in PR #289, not merged), so the hosts block stays the real guard. #286 is answered: 0.7.3 to 0.8.0 keeps root on webOS 10.
- The webOS 26 update has wiped homebrew apps on one C2 (#295, one report) and lost root on a C5 after stalled updates (#294). Keep firmware updates blocked.
- free-my-tv #612: late webOS 25 firmware (10.1.7, 10.1.8) keeps port 9922 closed with Developer Mode on. This does not touch a rooted TV, but it is another reason not to update.
- manifestbro is still active (webOS 5.3 to 11.2). It is the way back if root is ever lost.

### Forks and small ideas

- Forks of Lumen are quiet. Only spaceXrace has its own code (above). ammar027, Pierregvx and codefarm-eu have pushed nothing since 2026-12-01. braunglasrakete's "Lumen Mod" now has its own app id, on the old web Lumen.
- spaceXrace `b1e0022` also closes LG's "reconnect Bluetooth device?" alert by reading its action and sending it with luna-send.
- native-tv #78 and Glasshouse #2006: an app or input opened from Home just after a wake stays in front and is not covered by Home again.
- Glasshouse #2029 (G4, 11.2): when no card or Home window is in front for 10 s with the screen on, open Home again. It reads the window list from `getForegroundWindowInfo`, because `getForegroundAppInfo` gives an empty id both for Home and for nothing.
- Glasshouse #2066 is a request for a frosted-glass tvOS Dock: other users want what Lumen has.
