#!/bin/bash
# inside.sh <Keepskip.app>: shows what is inside the finished app and stops if something Apple asks for is missing
set -uo pipefail
a=$1; bad=0; no() { echo "::error::$1"; bad=1; }; get() { plutil -extract "$1" raw "$a/Info.plist" 2>/dev/null; }
echo "Version $(get CFBundleShortVersionString), build $(get CFBundleVersion), iOS $(get MinimumOSVersion) or later, made with the $(get DTSDKName) SDK"; du -sh "$a" "$a/$(get CFBundleExecutable)"
[ "$(get UIDeviceFamily.0)" = 1 ] && [ -z "$(get UIDeviceFamily.1)" ] || no "The app isn't for the iPhone only"
[ "$(get ITSAppUsesNonExemptEncryption)" = false ] || no "The answer about encryption is missing"
[ -n "$(get NSPhotoLibraryUsageDescription)" ] || no "The reason for reading photos is missing"
for l in en ko ja zh-Hans zh-Hant es fr de; do t=$(plutil -extract NSPhotoLibraryUsageDescription raw "$a/$l.lproj/InfoPlist.strings" 2>/dev/null) && echo "$l: $t" || no "The permission text is missing in $l"; done
icon=$(xcrun assetutil --info "$a/Assets.car" | grep -A12 '"Name" : "AppIcon"' || true); [ -n "$icon" ] && xcrun assetutil --info "$a/Assets.car" | grep -E '"(Appearance|Name|PixelWidth|Opaque)"' | sort | uniq -c || no "The icon is missing"
[ -d "$a/LaunchScreen.storyboardc" ] && [ "$(get UILaunchStoryboardName)" = LaunchScreen ] || no "The launch screen is missing"
for i in LaunchLogo LaunchGround; do [ "$(xcrun assetutil --info "$a/Assets.car" | grep -c "\"Name\" : \"$i\"")" -ge 2 ] || no "$i is missing, or has no dark version"; done
p="$a/PrivacyInfo.xcprivacy"; [ -f "$p" ] && plutil -lint "$p" || no "The privacy manifest is missing"
# What Apple wants a reason for: https://developer.apple.com/documentation/bundleresources/describing-use-of-required-reason-api
b="$a/$(get CFBundleExecutable)"; names=$(nm -u "$b" 2>/dev/null; strings -a "$b")
n=$(grep -ci fts5 <<<"$names"); [ "$n" = 0 ] || no "SQLite was built without the settings in app/.cargo/config.toml"
says() { grep -q "NSPrivacyAccessedAPICategory$1" "$p" 2>/dev/null; }
look() { f=$(grep -xE "$2" <<<"$names" | sort -u | tr '\n' ' '); echo "$1: ${f:-nothing}"; [ -z "$f" ] || says "$1" || no "$1 is used but not in the privacy manifest"; }
look FileTimestamp '_(stat|fstat|fstatat|lstat|getattrlist|fgetattrlist|getattrlistat|getattrlistbulk)|_?NSFile(Creation|Modification)Date|_?NSURL(Creation|ContentModification)DateKey|creationDate|modificationDate|fileModificationDate'
look SystemBootTime '_mach_absolute_time|systemUptime'
look DiskSpace '_(statfs|statvfs|fstatfs|fstatvfs)|_?NSURLVolume(Available|Total)Capacity.*Key|_?NSFileSystem(Free)?Size|systemFreeSize|systemSize'
look ActiveKeyboards 'activeInputModes'
look UserDefaults '_OBJC_CLASS_\$_NSUserDefaults|NSUserDefaults|standardUserDefaults'
exit $bad
