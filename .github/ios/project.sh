#!/bin/bash
# project.sh [build number]: makes the Xcode project of the iPhone app and adds what Tauri's own project doesn't have: the icon, the launch screen, the permission texts in eight languages and the privacy manifest. Run it in the app folder.
# The app is for the iPhone only for now. Its iPad layout hasn't been made, and an app that has been released for the iPad can't leave it again.
set -euo pipefail
npx tauri ios init --ci --skip-targets-install ${1:+--config "{\"bundle\":{\"iOS\":{\"bundleVersion\":\"$1\"}}}"}
p=src-tauri/gen/apple; i=$p/Assets.xcassets/AppIcon.appiconset
rm -rf "$i"; cp -R src-tauri/ios/AppIcon.appiconset "$i"; cp -R src-tauri/ios/Launch*.imageset "$p/Assets.xcassets/"; cp src-tauri/ios/LaunchScreen.storyboard "$p/"
cp src-tauri/ios/PrivacyInfo.xcprivacy "$p/keepskip_iOS/"; cp -R src-tauri/lproj/*.lproj "$p/keepskip_iOS/"
perl -0pi -e 's/^( *)ENABLE_BITCODE: false\n/$&$1TARGETED_DEVICE_FAMILY: "1"\n/m or die "project.yml has changed\n"' "$p/project.yml"
(cd "$p" && xcodegen generate)
