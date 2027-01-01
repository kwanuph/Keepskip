#!/bin/bash
# clip.sh <phone> <file>: records the phone's screen for a few seconds, as a sample video. The recorder can take long to begin, and until then it misses the signal to stop.
log=$(mktemp); xcrun simctl io "$1" recordVideo --codec=h264 --force "$2" > "$log" 2>&1 & v=$!
for w in $(seq 60); do grep -q "Recording started" "$log" && break; sleep 1; done
sleep 2; xcrun simctl launch "$1" com.apple.Preferences; sleep 4; xcrun simctl terminate "$1" com.apple.Preferences; sleep 2
for w in $(seq 30); do kill -0 $v 2>/dev/null || break; [ $((w % 10)) != 1 ] || kill -INT $v; sleep 1; done
kill -9 $v 2>/dev/null; cat "$log"; ls -l "$2"
