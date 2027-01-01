// Loads the photo library of a simulator, sorts a few photos with real swipes, plays a video, and deletes two photos. Then sorts the rest automatically, into albums.
// The tests run in the order of their names, and each one goes on from what the one before it left. If the video fails, the rest is still tested.
// OUT: folder for the screenshots. The photos come from ios.yml.
import XCTest

final class Check: XCTestCase {
    let app = XCUIApplication(bundleIdentifier: "co.antimeridian.keepskip")
    let system = XCUIApplication(bundleIdentifier: "com.apple.springboard")
    let out = ProcessInfo.processInfo.environment["OUT"] ?? NSTemporaryDirectory()
    var count = 0

    override func setUp() {
        continueAfterFailure = false
    }

    override func tearDown() {
        shot("end")
    }

    func shot(_ name: String) {
        count += 1
        let test = self.name.first(where: \.isNumber).map(String.init) ?? ""
        let file = URL(fileURLWithPath: out).appendingPathComponent(String(format: "%@_%02d_%@.png", test, count, name))
        do { try XCUIScreen.main.screenshot().pngRepresentation.write(to: file) } catch { print("No screenshot: \(error)") }
    }

    /// The first button whose name starts with one of these
    func button(_ names: String..., on side: XCUIApplication? = nil) -> XCUIElement {
        pick(names.map { NSPredicate(format: "label BEGINSWITH %@", $0) }, side ?? app)
    }

    /// Buttons that stay pressed count as switches, and the ones in a menu as menu items
    func pick(_ names: [NSPredicate], _ side: XCUIApplication) -> XCUIElement {
        let kinds = [XCUIElement.ElementType.button, .switch, .toggle, .menuItem].map { NSPredicate(format: "elementType == %d", $0.rawValue) }
        let all = [NSCompoundPredicate(orPredicateWithSubpredicates: kinds), NSCompoundPredicate(orPredicateWithSubpredicates: names)]
        return side.descendants(matching: .any).matching(NSCompoundPredicate(andPredicateWithSubpredicates: all)).firstMatch
    }

    func see(_ e: XCUIElement, _ what: String, within: TimeInterval = 20) {
        if e.waitForExistence(timeout: within) { return }
        let names = { (a: XCUIApplication) in a.buttons.allElementsBoundByIndex.map(\.label) }
        XCTFail("Missing: \(what). Buttons in the app: \(names(app)), from the system: \(names(system))")
    }

    func press(_ e: XCUIElement, _ what: String, within: TimeInterval = 20) {
        see(e, what, within: within)
        e.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5)).tap()
        sleep(2)
    }

    /// A tap can get lost while the simulator is busy, so this taps again if nothing came of it
    func press(_ e: XCUIElement, _ what: String, until next: XCUIElement, _ name: String) {
        for _ in 0..<3 {
            press(e, what)
            if next.waitForExistence(timeout: 10) { return }
        }
        see(next, name)
    }

    /// Swipes the photo the way a thumb does
    func swipe(_ dx: CGFloat, _ dy: CGFloat) {
        let from = app.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.42))
        from.press(forDuration: 0.03, thenDragTo: from.withOffset(CGVector(dx: dx, dy: dy)), withVelocity: .fast, thenHoldForDuration: 0)
        sleep(1)
    }

    /// A button with exactly this name. The space before a number may be missing.
    func exact(_ name: String) -> XCUIElement {
        pick([NSPredicate(format: "label MATCHES %@", name.replacingOccurrences(of: " ", with: " ?"))], app)
    }

    func expect(_ name: String) {
        see(exact(name), "“\(name)”", within: 8)
    }

    /// Only while looking for the cause of missed taps: the same tap in different ways, with what the page heard
    func test0Touches() {
        continueAfterFailure = true
        let heard = { (_ name: String) in
            self.shot(name)
            print("== \(name): \(self.app.staticTexts.matching(NSPredicate(format: "label BEGINSWITH 'TRACE'")).firstMatch.label)")
        }
        let at = { (_ x: CGFloat, _ y: CGFloat) in self.app.coordinate(withNormalizedOffset: .zero).withOffset(CGVector(dx: x, dy: y)) }
        app.launch()
        see(button("Next"), "Next", within: 180)
        sleep(4)
        let video = button("Videos")
        print("== frames: window \(app.frame), Videos \(video.frame), Photos \(button("Photos").frame), Next \(button("Next").frame)")
        for v in app.descendants(matching: .any).matching(NSPredicate(format: "label MATCHES 'V[A-K]'")).allElementsBoundByIndex { print("== \(v.label) \(v.elementType.rawValue) \(v.frame)") }
        heard("before")
        press(video, "Videos")
        heard("by-frame")
        print("== value \(String(describing: video.value))")
        at(295, 340).tap()
        sleep(2)
        heard("by-place")
        print("== value \(String(describing: video.value))")
        at(295, 340).press(forDuration: 0.15)
        sleep(2)
        heard("longer")
        print("== value \(String(describing: video.value))")
        at(295, 262).tap()
        sleep(2)
        heard("picture")
        print("== value \(String(describing: video.value))")
        if video.value as? String != "1" { at(295, 340).tap(); sleep(2) }

        press(button("Next"), "Next", until: button("Allow Full Access", "Allow Access to All", on: system), "the photo permission")
        press(button("Allow Full Access", "Allow Access to All", on: system), "the photo permission")
        see(button("Start sorting"), "Start sorting", within: 90)
        sleep(2)
        let pics = { print("== \(self.app.staticTexts.matching(NSPredicate(format: "label BEGINSWITH 'PICS'")).firstMatch.label)") }
        pics()
        press(button("Start sorting"), "Start sorting")
        expect("Keep")
        sleep(1)
        pics()
        at(201, 380).tap()
        sleep(3)
        heard("photo")
        if exact("Back").exists { press(exact("Back"), "Back") }
        swipe(0, 190)
        press(button("Home"), "Home")
        let folder = button("January")
        print("== folder \(folder.frame)")
        at(folder.frame.midX, folder.frame.minY - 40).tap()
        sleep(2)
        heard("folder")
        if exact("Home").exists { press(exact("Home"), "Home") }
        press(folder, "the folder’s name")
        heard("name")

        XCUIDevice.shared.appearance = .dark
        sleep(4)
        print("== appearance \(XCUIDevice.shared.appearance.rawValue)")
        heard("dark")
        let other = XCUIApplication(bundleIdentifier: "com.apple.Preferences")
        other.launch()
        sleep(2)
        shot("dark-settings")
        app.activate()
        sleep(3)
        heard("dark-back")
        app.terminate()
        app.launch()
        sleep(6)
        heard("dark-again")
        XCUIDevice.shared.appearance = .light
        sleep(3)
        heard("light-again")
    }

    func test1Sorting() {
        app.launch()
        see(button("Next"), "Next", within: 180)
        sleep(2)
        shot("start")
        let videos = button("Videos")
        press(videos, "Videos")
        shot("chosen")
        print("Videos is checked: \(String(describing: videos.value)), at \(videos.frame)")
        if videos.value as? String != "1" {
            continueAfterFailure = true
            XCTFail("Tapping Videos didn’t choose it. Its frame is \(videos.frame)")
            app.coordinate(withNormalizedOffset: .zero).withOffset(CGVector(dx: 295, dy: 340)).tap()
            sleep(1)
            continueAfterFailure = false
        }
        let allow = button("Allow Full Access", "Allow Access to All", on: system)
        press(button("Next"), "Next", until: allow, "the photo permission")
        press(allow, "the photo permission")
        see(button("Start sorting"), "Start sorting", within: 90)
        sleep(2)
        shot("loaded")
        press(button("Start sorting"), "Start sorting")
        expect("Keep")
        sleep(1)
        shot("sort")

        swipe(0, -190)
        shot("up")
        swipe(0, -190)
        swipe(-170, 0)
        see(button("Bring all back"), "the button for the photo that was kept", within: 8)
        swipe(170, 0)
        expect("Skip 1")
        shot("swiped")
        press(button("Undo"), "Undo")
        expect("Skip")
        swipe(0, 190)
        shot("folder")
        press(button("All folders"), "All folders")
        shot("folders")
        press(button("New folder"), "New folder")
        let name = app.textFields.firstMatch
        see(name, "the field for the folder’s name")
        name.typeText("Trip")
        shot("name")
        press(button("Create and add"), "Create and add")
        shot("trip")
    }

    /// Skips ahead to the video and plays it
    func test2Video() {
        app.launch()
        press(button("Continue sorting"), "Continue sorting", within: 180)
        expect("Keep")
        let length = app.staticTexts.matching(NSPredicate(format: "label MATCHES %@", "[0-9]+:[0-9][0-9]")).firstMatch
        for _ in 0..<30 where !length.exists { swipe(170, 0) }
        see(length, "the length of the video")
        shot("video")
        app.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.42)).tap()
        see(exact("Pause"), "Pause, so the video is playing")
        sleep(2)
        shot("playing")
        press(exact("Back"), "Back")
        press(button("Home"), "Home")
        shot("home")
    }

    func test3Deleting() {
        app.launch()
        press(exact("To delete 2"), "To delete 2", within: 180)
        shot("bin")
        press(button("Delete 2 files"), "Delete 2 files")
        see(system.alerts.firstMatch, "the question about deleting")
        shot("ask")
        press(button("Don’t Allow", "Don't Allow", on: system), "Don’t Allow")
        shot("refused")
        press(button("Delete 2 files"), "Delete 2 files")
        press(button("Delete", on: system), "Delete")
        sleep(2)
        shot("deleted")

        app.terminate()
        app.launch()
        see(button("Continue sorting"), "Continue sorting after opening the app again", within: 180)
        XCTAssertFalse(button("To delete").exists, "Nothing is left to delete")
        sleep(2)
        shot("again")
        XCUIDevice.shared.appearance = .dark
        sleep(4)
        print("The phone is set to \(XCUIDevice.shared.appearance.rawValue), where 2 is dark")
        shot("dark")

        // The folder is an album, so iOS asks before it goes
        print("Trip is at \(button("Trip").frame)")
        press(button("Trip"), "the folder")
        shot("trip")
        press(button("More"), "More")
        press(button("Delete folder"), "Delete folder")
        press(button("Delete", on: system), "Delete, for the album")
        sleep(2)
        shot("untripped")
        XCTAssertFalse(button("Trip").exists, "The folder is gone")
    }

    func test4Automatically() {
        XCUIDevice.shared.appearance = .light
        app.launch()
        let start = button("Sort automatically"), save = pick([NSPredicate(format: "label MATCHES %@", "Sort [0-9]+ files?")], app)
        press(start, "Sort automatically", within: 180)
        shot("auto-look")
        see(save, "the button that saves the folders", within: 180)
        sleep(2)
        shot("auto-result")
        press(save, "the button that saves the folders")
        sleep(3)
        shot("auto-saved")
        XCTAssertFalse(start.exists, "The photos are in folders")

        // The folders are albums by now, so iOS asks before they go
        press(button("Undo"), "Undo")
        press(button("Delete", on: system), "Delete, for the albums")
        see(start, "Sort automatically, after undoing it")
        sleep(2)
        shot("auto-undone")
        press(start, "Sort automatically")
        press(save, "the button that saves the folders", within: 180)
        sleep(6)
        shot("auto-again")
    }
}
