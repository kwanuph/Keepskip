#!/bin/bash
# phone.sh <name> [keep]: makes a new phone, starts it and prints its id. What happens goes to the log.
# A new simulator comes with six sample photos. iOS makes new thumbnails for them on the first start, and GitHub's Macs never finish decoding the one that is HEIC. Every other request to the photo library waits behind it, from any app.
# So the samples are taken out before the first start, unless "keep" is given. Found and explained in https://github.com/Blotch-Smart-Frames/AngularLynx/pull/1060.
id=$(xcrun simctl create "$1" "iPhone 17 Pro"); media="$HOME/Library/Developer/CoreSimulator/Devices/$id/data/Media"
{ find "$media/DCIM" -type f; [ "$2" = keep ] || rm -rf "$media/DCIM" "$media/PhotoData"; t=$(date +%s); xcrun simctl boot "$id"; xcrun simctl bootstatus "$id" -b | tail -1; echo "Started in $(($(date +%s) - t)) s"; } >&2
echo "$id"
