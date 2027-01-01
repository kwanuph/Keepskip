#!/bin/bash
# phone.sh <name> <folder>: makes a new phone without photos, starts it and prints its id. The sample photos it came with go to the folder, apart from the HEIC one. With "keep" for a folder, they stay in the phone.
# A new simulator has six sample photos. iOS makes new thumbnails for them on the first start, and GitHub's Macs never finish decoding the one that is HEIC. Every other request to the photo library waits behind it, from any app.
# Found and explained in https://github.com/Blotch-Smart-Frames/AngularLynx/pull/1060.
id=$(xcrun simctl create "$1" "iPhone 17 Pro"); media="$HOME/Library/Developer/CoreSimulator/Devices/$id/data/Media"
{
  find "$media/DCIM" -type f
  [ "$2" = keep ] || { cp "$media"/DCIM/*/*.JPG "$2"; rm -rf "$media/DCIM" "$media/PhotoData"; }
  t=$(date +%s); xcrun simctl boot "$id"; xcrun simctl bootstatus "$id" -b | tail -1; echo "Started in $(($(date +%s) - t)) s"
} >&2
echo "$id"
