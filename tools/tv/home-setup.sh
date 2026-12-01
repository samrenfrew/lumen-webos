#!/bin/sh
# Makes Lumen the TV's Home app and the app the TV opens when it is switched on. Runs on the TV as root, from /var/lib/homehook/.
# Background and sources: docs/home-and-power-on.md, docs/research/prior-art.md (Hearth 2.0, Glasshouse).
# The Home takeover is adapted from Glasshouse (rorygallagher2024/glasshouse, MIT): server/lib/home-takeover.js and samrescan.js.
#
#   sh home-setup.sh check              read only: what this TV has, and whether each method can work here. Run this first.
#   sh home-setup.sh status             read only: what is in place now.
#   sh home-setup.sh state              read only: the same as key=value lines, for Lumen's Settings (lib/tvsetup.ts).
#   sh home-setup.sh native-home on     Home, Exit and Back out of an app open Lumen: a stand-in app under LG Home's id is bind-mounted
#                                       over LG Home's folder, and the stand-in opens Lumen. Redone at each boot by the guard.
#   sh home-setup.sh native-home off    back to LG Home.
#   sh home-setup.sh lg-home            opens LG's own Home once: the stand-in is unmounted, and mounted again as soon as another app is
#                                       in front, so Home opens Lumen again after that.
#   sh home-setup.sh power-on on        the power button, the TV's own button and a cold start open Lumen (a copy of bootd's file).
#                                       Starts working after one full restart (`reboot`).
#   sh home-setup.sh power-on off       the TV opens its last input again from the next restart.
#   sh home-setup.sh saver-mount on     LG's screensaver app becomes Lumen Screensaver: a copy of the native side app under LG's screensaver
#                                       id, with Lumen's settings, pictures and fonts, is bind-mounted over LG's folder (docs/plans/side-apps.md
#                                       section 4, docs/plans/native-saver.md). Redone at each boot by the guard, which also stages the copy
#                                       again after the side app, Lumen's pictures or the fonts change. Refuses the old web side app.
#   sh home-setup.sh saver-mount off    back to LG's screensaver.
#   sh home-setup.sh retire-web         uninstalls the web Lumen and its Guide and Quick Settings, once Lumen Native is installed. Home and
#                                       power-on move to Lumen Native first if they named the web Lumen. bootd reads its copy only at a full
#                                       restart, so while it still names the web Lumen the uninstall waits for the guard at the next restart:
#                                       a switch-on that asks for a missing app opens LG's Apps store on an error page instead.
#   sh home-setup.sh overlay <feature> on|off
#                                       switches one of Lumen Overlay's features (guide, quick, saver, dock; docs/plans/one-overlay.md) on or
#                                       off. Writes only the flag watch.sh reads (overlay-<feature>-off); nothing is installed or removed.
#   sh home-setup.sh retire-side        uninstalls the old side apps (Lumen Guide, Quick Settings and Screensaver), once Lumen Overlay is
#                                       installed. The guard does it too.
#   sh home-setup.sh crash-fallback     run by watch.sh when Lumen keeps closing as it starts: LG Home is put back, and Home, Back,
#                                       wake and power-on leave Lumen alone until that build is replaced, the TV restarts, or
#                                       native-home on is run again.
#   sh home-setup.sh crash-retry        run by watch.sh while the fallback holds: once a new Lumen build is installed, Home opens it again.
#   sh home-setup.sh guard              run at each boot (and each TV scripts restart) by 60-homehook: undoes the mounts if no Lumen
#                                       build is installed, mounts them again, and removes the power-on copy if a firmware update
#                                       changed LG's own file.
#
# Nothing here changes LG's own files: the mount only covers them. Every change is logged to /tmp/homehook.log and can be undone with the
# "off" commands, or by hand:
#   rm -f /var/luna/preferences/bootd.json; reboot
#   rm -f /var/lib/homehook/home-mount; reboot
#   rm -f /var/lib/homehook/saver-mount; reboot
export PATH="/bin:/sbin:/usr/bin:/usr/sbin:$PATH"

HH="${HH:-/var/lib/homehook}"
APPS="${APPS:-/media/developer/apps/usr/palm/applications}"
ME="com.samrenfrew.lumen.native com.samrenfrew.lumen com.samrenfrew.lumen.dev"
LGHOME=com.webos.app.home
STOCK="${STOCK:-/etc/palm/bootd.json}"
OVERRIDE="${OVERRIDE:-/var/luna/preferences/bootd.json}"
BOOTD_BIN="${BOOTD_BIN:-/usr/sbin/bootd}"
OVR_SUM="$HH/bootd-override.md5"     # the sum of the copy we wrote: a copy with another sum is someone else's and is left alone
STOCK_SUM="$HH/bootd-stock.md5"      # LG's file when we wrote the copy: if it changes (firmware update), the copy goes
HOME_BACKUP="$HH/defaultApps.backup.json"
LGHOME_DIR="${LGHOME_DIR:-/usr/palm/applications/$LGHOME}"
STAND_IN="$HH/home-app"               # the stand-in Home app, mounted over LG Home's folder
TAKEOVER="$HH/home-mount"          # holds the Lumen id while the takeover is on; the guard mounts again at each boot
CRASHED="${CRASHED:-/tmp/lumen-crashed}"   # the build that kept closing, while LG Home stands in for it; gone at a restart
LGSAVER=com.webos.app.screensaver
LGSAVER_DIR="${LGSAVER_DIR:-/usr/palm/applications/$LGSAVER}"
OVERLAY=com.samrenfrew.lumen.native.overlay
OLD_SIDE="com.samrenfrew.lumen.native.guide com.samrenfrew.lumen.native.quick com.samrenfrew.lumen.native.saver"
OVERLAY_FEATURES="guide quick saver dock"
SAVER=com.samrenfrew.lumen.native.saver   # or Lumen Overlay when installed, which is the screensaver when launched with no mode
SAVER_MAIN=lumen-saver
[ -d "$APPS/com.samrenfrew.lumen.native.overlay" ] && SAVER=com.samrenfrew.lumen.native.overlay && SAVER_MAIN=lumen-overlay
NATIVE=com.samrenfrew.lumen.native
WEB="com.samrenfrew.lumen com.samrenfrew.lumen.guide com.samrenfrew.lumen.quick"
RETIRE="$HH/retire-web"              # there while the web Lumen waits for a restart to be uninstalled
SAVER_COPY="$HH/saver-app"           # the side app with LG's screensaver id, mounted over LG's screensaver folder
SAVER_FLAG="$HH/saver-mount"         # there while the screensaver mount is on; the guard mounts again at each boot
BLOCK_SCHEMA=/etc/palm/schemas/sam/applicationManager.blockSystemApp.schema
LOADED="${LOADED:-/tmp/lumen-poweron.loaded}"   # what bootd read at this boot (written once per boot by the guard): an app id or "off"
REASONS="remoteKey localKey micomPower wakeOnLan wakeOnWiFi"
LOG="${LOG:-/tmp/homehook.log}"
LUNA="${LUNA:-luna-send}"

log () { echo "$(date +%T) home-setup: $*" >> "$LOG"; }
say () { echo "$*"; log "$*"; }
sum () { md5sum "$1" 2>/dev/null | cut -d ' ' -f 1; }
installed () { [ -f "$APPS/$1/appinfo.json" ]; }

# the Lumen build to point at: $1 if given (must be one of ME), else the stable build if installed, else the dev build
target () {
  if [ -n "$1" ]; then
    for id in $ME; do [ "$1" = "$id" ] && installed "$id" && { echo "$id"; return 0; }; done
    return 1
  fi
  for id in $ME; do installed "$id" && { echo "$id"; return 0; }; done
  return 1
}
any_lumen () { for id in $ME; do installed "$id" && return 0; done; [ ! -d "$APPS" ]; }   # no apps folder (not mounted yet) counts as installed

ours () { [ -s "$OVERRIDE" ] && [ -f "$OVR_SUM" ] && [ "$(sum "$OVERRIDE")" = "$(cat "$OVR_SUM")" ]; }

home_app () {   # the app general.defaultApps.home names, or ''
  $LUNA -n 1 luna://com.webos.settingsservice/getSystemSettings '{"category":"general","keys":["defaultApps"]}' 2>/dev/null \
    | tr -d '\n' | sed -n 's/.*"defaultApps": *{[^}]*"home": *"\([^"]*\)".*/\1/p'
}
# the takeover is in place: LG Home's folder is the stand-in's
mounted () { [ "$(stat -c %d:%i "$LGHOME_DIR" 2>/dev/null)" = "$(stat -c %d:%i "$STAND_IN" 2>/dev/null)" ] && [ -d "$STAND_IN" ]; }
# the app Home opens: the takeover's Lumen while mounted, else the system setting
home_now () { if mounted; then cat "$TAKEOVER" 2>/dev/null; else home_app; fi; }
app_category () {   # the appCategory array the app manager has for $1, as printed
  $LUNA -n 1 luna://com.webos.service.applicationmanager/getAppInfo "{\"id\":\"$1\",\"properties\":[\"id\",\"appCategory\"]}" 2>/dev/null \
    | tr -d '\n ' | sed -n 's/.*"appCategory":\(\[[^]]*\]\).*/\1/p'
}

do_check () {
  echo "== Lumen builds installed"
  for id in $ME; do installed "$id" && echo "  $id: yes, appCategory $(app_category "$id")" || echo "  $id: no"; done
  echo "  LG Home ($LGHOME) appCategory: $(app_category "$LGHOME")"
  echo "== Native Home (takeover)"
  if [ -f "$BLOCK_SCHEMA" ]; then echo "  blockSystemApp: yes"; else echo "  blockSystemApp: NO (native-home on will refuse)"; fi
  echo "  LG Home process: $(lghome_pids)"
  mounted && echo "  mounted: yes, opens $(cat "$TAKEOVER" 2>/dev/null)" || echo "  mounted: no"
  echo "  general.defaultApps.home: $(home_app)"
  echo "== Power-on app (bootd)"
  if grep -q "$OVERRIDE" "$BOOTD_BIN" 2>/dev/null; then echo "  bootd names $OVERRIDE: yes"; else echo "  bootd names $OVERRIDE: NO (this method will not work here)"; fi
  if grep -q firstAppByPowerOnReason "$STOCK" 2>/dev/null; then echo "  $STOCK has firstAppByPowerOnReason: yes"; else echo "  $STOCK has firstAppByPowerOnReason: NO (this method will not work here)"; fi
  if command -v node >/dev/null 2>&1; then echo "  node: yes (needed to write the copy)"; else echo "  node: NO (power-on on will refuse)"; fi
  echo "  LG's table:"
  if command -v node >/dev/null 2>&1; then
    node -e 'var t=JSON.parse(require("fs").readFileSync(process.argv[1],"utf8")).common.firstAppByPowerOnReason;Object.keys(t).forEach(function(k){console.log("    "+k+": "+t[k])})' "$STOCK" 2>&1
  else grep -A15 firstAppByPowerOnReason "$STOCK" | sed 's/^/    /'; fi
  [ -f "$OVERRIDE" ] && { ours && echo "  a copy is in place (ours)" || echo "  a copy is in place that is NOT ours: power-on on will refuse"; }
  echo "  last power-on reason: $($LUNA -n 1 luna://com.webos.service.tvpower/power/getPowerOnReason '{}' 2>&1 | tr -d '\n')"
  echo "  bootd's loaded copy is only read at a full restart; status shows what is on disk."
}

do_status () {
  echo "native-home: $(home_now)$(mounted && echo ' (takeover mounted)')$(crashed && echo ' (LG Home stands in: Lumen kept closing)')"
  if ours; then
    echo "power-on: $(override_app) (ours; from the next full restart if just set)"
  elif [ -f "$OVERRIDE" ]; then echo "power-on: a copy that is not ours is in place"
  else echo "power-on: off (LG's own table)"; fi
  if saver_mounted; then echo "saver-mount: on"; elif [ -f "$SAVER_FLAG" ]; then echo "saver-mount: asked for, not in place"; else echo "saver-mount: off"; fi
}

override_app () { tr -d '\n' < "$OVERRIDE" 2>/dev/null | sed -n 's/.*"remoteKey" *: *"\([^"]*\)".*/\1/p'; }

# key=value lines: home (the Home app now), native (ok, or why it cannot be set), poweron (an app id, off or foreign),
# poweron_support (ok, or why not), poweron_loaded (what bootd read at this boot: an app id, off, or unknown when the guard has not run)
do_state () {
  echo "home=$(home_now)"
  if ! target >/dev/null; then echo native=no-lumen
  elif [ ! -f "$BLOCK_SCHEMA" ]; then echo native=no-block
  elif [ ! -d "$LGHOME_DIR" ]; then echo native=no-lghome
  else echo native=ok; fi
  if ours; then echo "poweron=$(override_app)"; elif [ -f "$OVERRIDE" ]; then echo poweron=foreign; else echo poweron=off; fi
  if ! grep -q "$OVERRIDE" "$BOOTD_BIN" 2>/dev/null; then echo poweron_support=no-bootd
  elif ! grep -q firstAppByPowerOnReason "$STOCK" 2>/dev/null; then echo poweron_support=no-table
  elif ! command -v node >/dev/null 2>&1; then echo poweron_support=no-node
  else echo poweron_support=ok; fi
  echo "poweron_loaded=$(cat "$LOADED" 2>/dev/null || echo unknown)"
  # saver: on (mounted and the app manager has it), off, or broken (asked for but not in place)
  if saver_mounted && [ "$(sam_type "$LGSAVER")" = native ]; then echo saver=on
  elif [ -f "$SAVER_FLAG" ]; then echo saver=broken
  else echo saver=off; fi
  for f in $OVERLAY_FEATURES; do if [ -f "$HH/overlay-$f-off" ]; then echo "overlay_$f=off"; else echo "overlay_$f=on"; fi; done
}

lghome_pids () {   # LG's own Home: the Flutter runner given its id (webOS 25), or its own program on older firmware
  for p in /proc/[0-9]*; do
    case "$({ tr '\0' ' ' < "$p/cmdline"; } 2>/dev/null)" in
      "/usr/bin/flutter-client -i $LGHOME"*|"/usr/bin/$LGHOME"*) echo "${p#/proc/}" ;;
    esac
  done
}

# the app manager reads an appinfo.json only when it scans: blocking and releasing one app ($1, else LG Home) makes it read that app
# again, without a restart
reread () {
  a="${1:-$LGHOME}"
  f=; grep -q forceBlockSystemApp "$BLOCK_SCHEMA" 2>/dev/null && f=',"forceBlockSystemApp":false'
  $LUNA -n 1 -w 8000 luna://com.webos.applicationManager/blockSystemApp "{\"id\":\"$a\"$f}" >/dev/null 2>&1
  # always released, even after a refused block: an app left blocked cannot launch
  for i in 1 2 3; do
    $LUNA -n 1 -w 8000 luna://com.webos.applicationManager/releaseBlockSystemApp "{\"id\":\"$a\"}" 2>/dev/null | grep -q '"returnValue": *true' && break
    sleep 1
  done
}
sam_type () { $LUNA -n 1 -w 8000 luna://com.webos.applicationManager/getAppInfo "{\"id\":\"${1:-$LGHOME}\"}" 2>/dev/null | tr -d '\n ' | sed -n 's/.*"type":"\([^"]*\)".*/\1/p'; }

# the stand-in: a blank page under LG Home's id that opens Lumen whenever it is shown, so Lumen stays one app
stage () {
  mkdir -p "$STAND_IN" || return 1
  [ -f "$STAND_IN/icon.png" ] || cp "$LGHOME_DIR/icon.png" "$STAND_IN/icon.png" 2>/dev/null
  cat > "$STAND_IN/appinfo.json" <<EOF
{
  "id": "$LGHOME",
  "version": "1.0.0",
  "vendor": "Lumen",
  "type": "web",
  "main": "index.html",
  "title": "Home",
  "icon": "icon.png",
  "iconColor": "#000000",
  "bgColor": "#000000",
  "resolution": "1920x1080",
  "visible": false,
  "disableBackHistoryAPI": true,
  "noSplashOnLaunch": true,
  "spinnerOnLaunch": false,
  "appCategory": ["home"],
  "requiredPermissions": ["applications", "applications.launcher", "applications.operation", "applications.internal"]
}
EOF
  cat > "$STAND_IN/index.html" <<EOF
<!doctype html><html><head><meta charset="utf-8"><style>html,body{margin:0;background:#000}</style></head><body><script>
function lumen () { try { var b = new PalmServiceBridge(); b.onservicecallback = function () {}; b.call("luna://com.webos.applicationManager/launch", JSON.stringify({id: "$1"})); } catch (e) {} }
// a hidden launch opens nothing; the preload manager's launches of Home still show, so watch.sh keeps Home off its list
// Home over Lumen: the first launch lands before this window shows, so it covers Lumen; ask again while still on top
var tries = 0, timer = 0;
function again () { timer = 0; if (document.hidden || ++tries > 6) return; lumen(); timer = setTimeout(again, 500); }
function shown () { if (document.hidden) return; lumen(); tries = 0; if (!timer) timer = setTimeout(again, 500); }
shown(); document.addEventListener("webOSRelaunch", shown, true); document.addEventListener("visibilitychange", shown);
</script></body></html>
EOF
}

# mount the stand-in, have the app manager read it, then stop LG's Home so the next Home opens the stand-in
take () {
  stage "$1" || { say "native-home: could not write the stand-in"; return 1; }
  mounted || mount --bind "$STAND_IN" "$LGHOME_DIR" || { say "native-home: the mount failed"; return 1; }
  reread
  if [ "$(sam_type)" != web ]; then give_back; say "native-home: the app manager did not take the stand-in; LG Home is back"; return 1; fi
  for pid in $(lghome_pids); do kill "$pid" 2>/dev/null; done
  return 0
}

give_back () {
  if mounted; then umount "$LGHOME_DIR" 2>/dev/null || umount -l "$LGHOME_DIR" 2>/dev/null; fi
  reread
  $LUNA -n 1 luna://com.palm.webappmanager/killApp "{\"appId\":\"$LGHOME\"}" >/dev/null 2>&1   # the stand-in's page, if it runs
}

native_on () {
  t=$(target "$1") || { say "native-home: no Lumen build installed${1:+ as $1}"; return 1; }
  rm -f "$CRASHED"
  [ -f "$BLOCK_SCHEMA" ] || { say "native-home: this TV has no blockSystemApp, so the app manager cannot be made to read the stand-in"; return 1; }
  [ -d "$LGHOME_DIR" ] || { say "native-home: no $LGHOME_DIR on this TV"; return 1; }
  take "$t" || return 1
  echo "$t" > "$TAKEOVER"; sync
  say "native-home on ($t): Home, Exit and Back out of an app open $t"
}

native_off () {
  rm -f "$TAKEOVER"; sync
  give_back
  # the earlier method (general.defaultApps.home) did nothing on this TV; clear it if a build of ours still has it
  case " $ME " in *" $(home_app) "*)
    $LUNA -n 1 luna://com.webos.settingsservice/setSystemSettings "{\"category\":\"general\",\"settings\":{\"defaultApps\":{\"home\":\"$LGHOME\"}}}" >/dev/null 2>&1 ;;
  esac
  say "native-home off: LG Home is back ($(sam_type))"
}

foreground () { $LUNA -n 1 luna://com.webos.applicationManager/getForegroundAppInfo '{}' </dev/null 2>/dev/null | sed -n 's/.*"appId": *"\([^"]*\)".*/\1/p'; }

lg_home () {
  if mounted; then
    touch /tmp/allow_lg_home
    give_back
    if [ "$(sam_type)" = web ]; then take "$(target "$(cat "$TAKEOVER")" || target)"; say "lg-home: the app manager kept the stand-in, so LG Home cannot open"; return 1; fi
    setsid sh "$0" lg-home-return </dev/null >/dev/null 2>&1 &
  fi
  $LUNA -n 1 luna://com.webos.applicationManager/launch "{\"id\":\"$LGHOME\"}" >/dev/null 2>&1
  say "lg-home: LG Home opened"
}

lg_home_return () {
  seen=0
  while [ -f "$TAKEOVER" ] && ! mounted && ! crashed; do
    app=$(foreground)
    [ "$app" = "$LGHOME" ] && seen=1
    [ "$seen" = 1 ] && [ -n "$app" ] && [ "$app" != "$LGHOME" ] && break
    sleep 2
  done
  [ -f "$TAKEOVER" ] && ! mounted && ! crashed && t=$(target "$(cat "$TAKEOVER")" || target) && take "$t" && log "lg-home: left LG Home, so the Home takeover is mounted again ($t)"
}

build_sum () { cat "$APPS/$1/lumen" "$APPS/$1/appinfo.json" 2>/dev/null | md5sum | cut -d ' ' -f 1; }
crashed () { [ -f "$CRASHED" ]; }
takeover_id () { cat "$TAKEOVER" 2>/dev/null || echo "$NATIVE"; }

crash_fallback () {
  crashed && return 0
  build_sum "$(takeover_id)" > "$CRASHED"
  for f in /tmp/lumen-native-*/starts; do [ -f "$f" ] && : > "$f"; done
  mounted && give_back
  $LUNA -n 1 luna://com.webos.applicationManager/launch "{\"id\":\"$LGHOME\"}" >/dev/null 2>&1
  $LUNA -n 1 luna://com.webos.notification/createToast '{"sourceId":"com.webos.app.home","message":"Lumen kept closing, so Home opens LG Home for now."}' >/dev/null 2>&1
  say "crash-fallback: Lumen kept closing as it started, so LG Home is back until a new build or a restart"
}

crash_retry () {
  crashed || return 0
  t=$(takeover_id)
  [ "$(build_sum "$t")" = "$(cat "$CRASHED")" ] && return 0
  rm -f "$CRASHED"
  if [ -f "$TAKEOVER" ] && ! mounted && t=$(target "$t"); then take "$t" || return 1; fi
  say "crash-retry: a new Lumen build is installed, so Home opens it again"
}

# ---- Lumen Screensaver in LG's screensaver's place (docs/plans/side-apps.md section 4) ----

saver_mounted () { [ -d "$SAVER_COPY" ] && [ "$(stat -c %d:%i "$LGSAVER_DIR" 2>/dev/null)" = "$(stat -c %d:%i "$SAVER_COPY" 2>/dev/null)" ]; }
saver_up () { $LUNA -n 1 -w 4000 luna://com.webos.service.tvpower/power/getPowerState '{}' 2>/dev/null | grep -q '"Screen Saver"'; }
# the files a staged copy carries besides the side app's: Lumen's bundled wallpaper pictures (not their -bg copies; local:<n> is
# photos/default-<n>.jpg) and the SF fonts, which the screensaver's jail cannot read where they are
saver_extras () {
  lt=$(target) && for f in "$APPS/$lt"/wallpapers/default-*.jpg; do case "$f" in *-bg.jpg) ;; *) [ -f "$f" ] && echo "$f" ;; esac; done
  for f in "$HH"/fonts/sf*.ttf; do [ -f "$f" ] && echo "$f"; done
}
# one sum over the side app's files (not config/, which watch.sh keeps up to date) and the extras, so the copy is staged again only
# when one of them changed
saver_sum () { { (cd "$APPS/$SAVER" && find . -type f | grep -v '^\./config/' | sort | xargs -r md5sum); saver_extras | xargs -r md5sum; } | md5sum | cut -d ' ' -f 1; }
saver_fresh () { [ "$(saver_sum)" = "$(cat "$SAVER_COPY/.lumen-sum" 2>/dev/null)" ]; }
# the native side app; the old web one has saver.html instead of lumen-saver
saver_native () { [ -f "$APPS/$SAVER/$SAVER_MAIN" ]; }

# $1/config as watch.sh keeps it: Lumen's settings and Immich server (with their mtimes), and tv.json, the TV's language and clock
saver_config () {
  mkdir -p "$1/config" || return 1
  for f in "$HH/lumen-config.json" "$HH/immich.json"; do
    [ -f "$f" ] && cp "$f" "$1/config/" && chmod 644 "$1/config/${f##*/}" && touch -r "$f" "$1/config/${f##*/}"
  done
  loc=$($LUNA -n 1 luna://com.webos.settingsservice/getSystemSettings '{"keys":["localeInfo"]}' 2>/dev/null | sed -n 's/.*"UI": *"\([A-Za-z0-9-]*\)".*/\1/p')
  hh=$($LUNA -n 1 luna://com.webos.service.systemservice/getPreferences '{"keys":["timeFormat"]}' 2>/dev/null | sed -n 's/.*"timeFormat": *"HH\([0-9]*\)".*/\1/p')
  case "$hh" in 12|24) [ -n "$loc" ] && printf '{"locale":"%s","clock":"%sh"}\n' "$loc" "$hh" > "$1/config/tv.json" && chmod 644 "$1/config/tv.json" ;; esac
  return 0
}

# a fresh copy of the side app with LG's screensaver id, its config, Lumen's pictures and the fonts; written aside and moved in, and
# only while it is not mounted
saver_stage () {
  rm -rf "$SAVER_COPY.new"
  cp -r "$APPS/$SAVER" "$SAVER_COPY.new" || { rm -rf "$SAVER_COPY.new"; return 1; }
  cat > "$SAVER_COPY.new/appinfo.json" <<EOF
{
  "id": "$LGSAVER",
  "version": "3.0.0",
  "vendor": "Lumen",
  "type": "native",
  "main": "$SAVER_MAIN",
  "title": "Screen Saver",
  "icon": "",
  "visible": false,
  "transparent": true,
  "supportRollingScreenMode": true,
  "defaultWindowType": "screenSaver",
  "noSplashOnLaunch": true,
  "nativeLifeCycleInterfaceVersion": 2,
  "requiredPermissions": ["all"]
}
EOF
  saver_config "$SAVER_COPY.new" || { rm -rf "$SAVER_COPY.new"; return 1; }
  mkdir -p "$SAVER_COPY.new/photos"
  for f in $(saver_extras); do
    case "$f" in *.ttf) mkdir -p "$SAVER_COPY.new/fonts" && cp "$f" "$SAVER_COPY.new/fonts/" ;; *) cp "$f" "$SAVER_COPY.new/photos/" ;; esac \
      || { rm -rf "$SAVER_COPY.new"; return 1; }
  done
  saver_sum > "$SAVER_COPY.new/.lumen-sum"
  # the screensaver's jail keeps the folder itself bound, so the folder stays and only what is in it is replaced
  mkdir -p "$SAVER_COPY" && find "$SAVER_COPY" -mindepth 1 -maxdepth 1 -exec rm -rf {} + \
    && find "$SAVER_COPY.new" -mindepth 1 -maxdepth 1 -exec mv {} "$SAVER_COPY/" \; && rmdir "$SAVER_COPY.new"
}

saver_give_back () {
  if saver_mounted; then umount "$LGSAVER_DIR" 2>/dev/null || umount -l "$LGSAVER_DIR" 2>/dev/null; fi
  reread "$LGSAVER"
}

# idempotent: stages the copy if the side app changed, mounts it if it is not, and has the app manager read it if it still has LG's
saver_on () {
  installed "$SAVER" || { say "saver-mount: Lumen Screensaver is not installed"; return 1; }
  if ! saver_native; then
    saver_mounted && saver_give_back
    say "saver-mount: the installed Lumen Screensaver is the old web app; it stays an overlay until the native one is installed"; return 1
  fi
  [ -f "$BLOCK_SCHEMA" ] || { say "saver-mount: this TV has no blockSystemApp, so the app manager cannot be made to read the copy"; return 1; }
  [ -d "$LGSAVER_DIR" ] || { say "saver-mount: no $LGSAVER_DIR on this TV"; return 1; }
  if ! saver_fresh; then
    # the copy must not change under a screensaver that is up; the next guard run (boot or TV scripts restart) stages it
    if saver_mounted && saver_up; then say "saver-mount: the screensaver is up; the new copy waits for the next restart of the TV scripts"; return 0; fi
    if saver_mounted; then umount "$LGSAVER_DIR" 2>/dev/null || umount -l "$LGSAVER_DIR" 2>/dev/null; fi
    saver_stage || { say "saver-mount: could not write the copy"; saver_give_back; return 1; }
  fi
  saver_mounted || mount --bind "$SAVER_COPY" "$LGSAVER_DIR" || { say "saver-mount: the mount failed"; return 1; }
  [ "$(sam_type "$LGSAVER")" = native ] || reread "$LGSAVER"
  if [ "$(sam_type "$LGSAVER")" != native ]; then saver_give_back; say "saver-mount: the app manager did not take the copy; LG's screensaver is back"; return 1; fi
  touch "$SAVER_FLAG"; sync
  say "saver-mount on: the TV's screensaver is Lumen Screensaver ($(sed -n 's/.*"version": *"\([0-9.]*\)".*/\1/p' "$APPS/$SAVER/appinfo.json" | head -1))"
}

saver_off () {
  # nothing in place: no block and release, so Lumen can call this at every launch
  [ -f "$SAVER_FLAG" ] || saver_mounted || return 0
  rm -f "$SAVER_FLAG"; sync
  saver_give_back
  say "saver-mount off: LG's screensaver is back ($(sam_type "$LGSAVER"))"
}

power_on () {
  t=$(target "$1") || { say "power-on: no Lumen build installed${1:+ as $1}"; return 1; }
  grep -q "$OVERRIDE" "$BOOTD_BIN" 2>/dev/null || { say "power-on: bootd on this TV does not read $OVERRIDE; nothing changed"; return 1; }
  grep -q firstAppByPowerOnReason "$STOCK" 2>/dev/null || { say "power-on: $STOCK has no firstAppByPowerOnReason table; nothing changed"; return 1; }
  command -v node >/dev/null 2>&1 || { say "power-on: no node on this TV to write the JSON safely; nothing changed"; return 1; }
  if [ -f "$OVERRIDE" ] && ! ours; then say "power-on: $OVERRIDE exists and is not ours; left alone"; return 1; fi
  new="$OVERRIDE.lumen-new"
  # LG's file with the power-on reasons pointed at Lumen; every other reason (casting, HDMI-CEC, timers) stays LG's
  node -e '
    var fs = require("fs"), a = process.argv;
    var o = JSON.parse(fs.readFileSync(a[1], "utf8"));
    if (!o.common || typeof o.common.firstAppByPowerOnReason !== "object") process.exit(3);
    a[4].split(" ").forEach(function (r) { o.common.firstAppByPowerOnReason[r] = a[3]; });
    fs.writeFileSync(a[2], JSON.stringify(o, null, 4) + "\n");
    JSON.parse(fs.readFileSync(a[2], "utf8"));
  ' "$STOCK" "$new" "$t" "$REASONS" 2>>"$LOG" || { rm -f "$new"; say "power-on: could not build the copy; nothing changed"; return 1; }
  # the sums reach storage before the copy is moved, so a power cut never leaves our copy without its sum
  sum "$new" > "$OVR_SUM" && sum "$STOCK" > "$STOCK_SUM" && sync && mv -f "$new" "$OVERRIDE" && sync \
    || { rm -f "$new"; say "power-on: writing the copy failed"; return 1; }
  say "power-on on ($t): written to $OVERRIDE. It starts working after a full restart (reboot)."
}

power_off () {
  rm -f "$OVERRIDE.lumen-new"
  if ours; then rm -f "$OVERRIDE" "$OVR_SUM" "$STOCK_SUM"; sync; say "power-on off: copy removed; the TV opens its last input from the next restart"
  elif [ -f "$OVERRIDE" ]; then say "power-on off: $OVERRIDE is not ours; left alone"
  else rm -f "$OVR_SUM" "$STOCK_SUM"; say "power-on off: nothing in place"; fi
}

do_guard () {
  # once per boot (/tmp is empty after a restart): note what bootd read, so Settings can say when a restart is still needed
  if [ ! -f "$LOADED" ]; then if ours; then override_app > "$LOADED"; else echo off > "$LOADED"; fi; fi
  # an empty copy (a power cut right after writing) is never valid
  if [ -f "$OVERRIDE" ] && [ ! -s "$OVERRIDE" ] && [ -f "$OVR_SUM" ]; then rm -f "$OVERRIDE" "$OVR_SUM" "$STOCK_SUM"; log "guard: empty power-on copy removed"; fi
  if ! any_lumen; then
    sleep 15   # a slow mount must not look like an uninstall
    if ! any_lumen; then
      log "guard: no Lumen build installed"
      ours && { rm -f "$OVERRIDE" "$OVR_SUM" "$STOCK_SUM"; sync; log "guard: power-on copy removed"; }
      { [ -f "$TAKEOVER" ] || mounted; } && native_off
      { [ -f "$SAVER_FLAG" ] || saver_mounted; } && saver_off
      return 0
    fi
  fi
  # the mount does not outlive a restart: put the takeover back once the app manager answers for LG Home (about 20 s into a boot)
  crashed && crash_retry
  if [ -f "$TAKEOVER" ] && ! mounted && ! crashed; then
    i=0; while [ $i -lt 60 ] && [ -z "$(sam_type)" ]; do sleep 2; i=$((i + 1)); done
    t=$(target "$(cat "$TAKEOVER")") || t=$(target)
    if [ -n "$t" ] && take "$t"; then log "guard: Home takeover mounted again ($t)"; else log "guard: Home takeover could not be mounted again"; fi
  fi
  # the screensaver mount: put back after a restart, staged again after the side app or its extras changed, and undone if the side app is gone
  if [ -f "$SAVER_FLAG" ]; then
    if ! installed "$SAVER"; then saver_off; log "guard: Lumen Screensaver is not installed, so LG's screensaver is back"
    elif ! saver_mounted || ! saver_fresh; then
      i=0; while [ $i -lt 60 ] && [ -z "$(sam_type "$LGSAVER")" ]; do sleep 2; i=$((i + 1)); done
      saver_on >/dev/null || log "guard: the screensaver mount could not be put back"
    fi
  fi
  if installed "$OVERLAY" && old_side_left; then
    i=0; while [ $i -lt 60 ] && [ -z "$(sam_type "$OVERLAY")" ]; do sleep 2; i=$((i + 1)); done
    retire_side >/dev/null || log "guard: the old side apps could not be uninstalled yet"
  fi
  if [ -f "$RETIRE" ] && ! web_named "$(cat "$LOADED")"; then
    i=0; while [ $i -lt 60 ] && [ -z "$(sam_type "$NATIVE")" ]; do sleep 2; i=$((i + 1)); done
    retire_web_now >/dev/null || log "guard: the web Lumen could not be uninstalled yet"
  fi
  if ours && [ "$(sum "$STOCK")" != "$(cat "$STOCK_SUM" 2>/dev/null)" ]; then
    rm -f "$OVERRIDE" "$OVR_SUM" "$STOCK_SUM"; sync
    log "guard: LG's $STOCK changed (firmware update?): power-on copy removed; run power-on on again"
  fi
}

web_named () { case " $WEB " in *" $1 "*) [ -n "$1" ] ;; *) false ;; esac; }

remove_app () {
  for service in dev/remove remove; do
    installed "$1" || return 0
    $LUNA -n 1 -w 30000 luna://com.webos.appInstallService/$service "{\"id\":\"$1\",\"subscribe\":false}" >/dev/null 2>&1
    i=0; while [ $i -lt 10 ] && installed "$1"; do sleep 1; i=$((i + 1)); done
  done
  ! installed "$1"
}

retire_web_now () {
  left=
  for id in $WEB; do remove_app "$id" || left="$left $id"; done
  [ -z "$left" ] || { say "retire-web: could not uninstall$left"; return 1; }
  rm -f "$RETIRE"; sync
  say "retire-web: the web Lumen, its Guide and its Quick Settings are uninstalled"
}

retire_web () {
  installed "$NATIVE" || { say "retire-web: Lumen Native is not installed, so the web Lumen stays"; return 1; }
  if web_named "$(cat "$TAKEOVER" 2>/dev/null)"; then native_on "$NATIVE" || return 1; fi
  if ours && web_named "$(override_app)"; then power_on "$NATIVE" || return 1; fi
  loaded=$(cat "$LOADED" 2>/dev/null)
  if [ -n "$loaded" ] && ! web_named "$loaded"; then retire_web_now; return; fi
  touch "$RETIRE"; sync
  say "retire-web: switching on opens the web Lumen until the TV restarts, so it is uninstalled at the next restart"
}

old_side_left () { for id in $OLD_SIDE; do installed "$id" && return 0; done; return 1; }

retire_side () {
  installed "$OVERLAY" || { say "retire-side: Lumen Overlay is not installed, so the old side apps stay"; return 1; }
  left=
  for id in $OLD_SIDE; do remove_app "$id" || left="$left $id"; done
  [ -z "$left" ] || { say "retire-side: could not uninstall$left"; return 1; }
  say "retire-side: the old Lumen Guide, Quick Settings and Screensaver are uninstalled; Lumen Overlay does all three"
}

overlay_feature () {
  case " $OVERLAY_FEATURES " in *" $1 "*) [ -n "$1" ] ;; *) false ;; esac || { echo "usage: overlay guide|quick|saver|dock on|off"; return 2; }
  case "$2" in
    on) rm -f "$HH/overlay-$1-off" ;;
    off) touch "$HH/overlay-$1-off" ;;
    *) echo "usage: overlay guide|quick|saver|dock on|off"; return 2 ;;
  esac
  sync
  say "overlay $1: $2"
}

case "$1" in
  check) do_check ;;
  status) do_status ;;
  state) do_state ;;
  native-home) case "$2" in on) native_on "$3" ;; off) native_off ;; *) echo "usage: native-home on [app-id] | off"; exit 2 ;; esac ;;
  power-on) case "$2" in on) power_on "$3" ;; off) power_off ;; *) echo "usage: power-on on [app-id] | off"; exit 2 ;; esac ;;
  saver-mount) case "$2" in on) saver_on ;; off) saver_off ;; *) echo "usage: saver-mount on | off"; exit 2 ;; esac ;;
  retire-web) retire_web ;;
  retire-side) retire_side ;;
  overlay) overlay_feature "$2" "$3" ;;
  lg-home) lg_home ;;
  lg-home-return) lg_home_return ;;
  crash-fallback) crash_fallback ;;
  crash-retry) crash_retry ;;
  guard) do_guard ;;
  *) sed -n '2,38p' "$0"; exit 2 ;;
esac
