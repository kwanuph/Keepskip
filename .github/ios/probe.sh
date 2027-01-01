#!/bin/bash
# probe.sh <how> <number>: starts a new phone, puts photos in it and asks for them with Probe.app. See probe.yml.
xcrun simctl shutdown all
how=$1; n=$2; m="$RUNNER_TEMP/media"; out="$RUNNER_TEMP/out"; mkdir -p "$out"; say() { echo "== $how $n: $*" | tee -a "$out/all.txt"; }
start() { local t=$(date +%s); xcrun simctl boot "$id"; xcrun simctl bootstatus "$id" -b | tail -1; say "started in $(($(date +%s) - t)) s"; }
# What the app has written after at most 40 seconds: "done" four times if everything was answered
ask() {
  xcrun simctl terminate "$id" test.probe 2>/dev/null; f="$(xcrun simctl get_app_container "$id" test.probe data)/Documents/probe.txt"; rm -f "$f"; xcrun simctl launch "$id" test.probe >/dev/null
  for w in $(seq 20); do sleep 2; k=$(grep -c '^done' "$f" 2>/dev/null); [ "$k" != 4 ] || break; done; say "$1: ${k:-0} of 4"; tee -a "$out/all.txt" < "$f"; [ "$k" = 4 ]
}
log() { xcrun simctl spawn "$id" log show --last 12m --predicate 'process == "assetsd" or process == "Probe"' --style compact 2>/dev/null | grep -vE 'tcc_send|TCCDEvent|xpc:connection' | cut -c1-320 | tail -6000 > "$out/$n-$1.log"; }
look() { for p in $(pgrep -x assetsd) $(pgrep -x Probe); do sudo sample "$p" 2 -file "$out/$n-$1-$(basename "$(ps -o comm= -p "$p")")-$p.txt" >/dev/null 2>&1; done; sudo chown -R "$USER" "$out"; }
id=$(xcrun simctl create "Probe $n" "iPhone 17 Pro"); start
[ -f "$m/clip.mp4" ] || bash .github/ios/clip.sh "$id" "$m/clip.mp4"
[ "$how" != wait ] || sleep 120
t=$(date +%s)
if [ "$how" = once ]; then xcrun simctl addmedia "$id" "$m"/*
else for f in "$m"/*.jpg; do xcrun simctl addmedia "$id" "$f"; done; [ "$how" = photos ] || xcrun simctl addmedia "$id" "$m/clip.mp4"; fi
say "photos added in $(($(date +%s) - t)) s, assetsd $(pgrep -x assetsd | tr '\n' ' ')"; sleep 10
[ "$how" != again ] || { xcrun simctl shutdown "$id"; start; sleep 10; }
xcrun simctl install "$id" "$RUNNER_TEMP/Probe.app"; xcrun simctl privacy "$id" grant photos test.probe
bad=0; if ask first; then look fine; log fine; else bad=1; look stuck; log stuck; ask later; pkill -9 -x assetsd; sleep 5; ask "after assetsd started again"; fi
xcrun simctl shutdown "$id"; xcrun simctl delete "$id"
exit $bad # So the steps tell which phones didn't answer
