#!/bin/bash
# phone.sh <name> <folder>: makes a new phone without photos, starts it and prints its id. The sample photos it came with go to the folder, apart from the HEIC one.
# A new simulator has six sample photos. iOS makes new thumbnails for them on the first start, and GitHub's Macs sometimes never finish decoding the one that is HEIC. Every other request to the photo library waits behind it, from any app.
# Found and explained in https://github.com/Blotch-Smart-Frames/AngularLynx/pull/1060.
# iOS 26.2, because 26.5 keeps all three processors of the free Macs busy. The photo library works at the lowest priority there and can wait minutes for its turn: photos were late in 8 of 43 starts with 26.5, and in none of 25 with 26.2.
ios=$(xcrun simctl list runtimes | grep -o 'com.apple.CoreSimulator.SimRuntime.iOS-26-2' | head -1)
id=$(xcrun simctl create "$1" "iPhone 17 Pro" $ios); media="$HOME/Library/Developer/CoreSimulator/Devices/$id/data/Media"
{
  echo "${ios:-iOS 26.2 is gone, so this is the newest}"; find "$media/DCIM" -type f
  cp "$media"/DCIM/*/*.JPG "$2"; rm -rf "$media/DCIM" "$media/PhotoData"
  t=$(date +%s); xcrun simctl boot "$id"; xcrun simctl bootstatus "$id" -b | tail -1; echo "Started in $(($(date +%s) - t)) s"
} >&2
echo "$id"
