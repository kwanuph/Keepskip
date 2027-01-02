// Answers the question about photos, goes through the tutorial, loads the photo library of a simulator, sorts a few photos with real swipes, plays a video, and deletes two photos. Then sorts the rest automatically, into albums.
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

    /// A place on this, from 0 to 1 across and down. Now and then the simulator says a button it has just found has no size, and a tap in its middle would land on its corner.
    func spot(_ e: XCUIElement, _ x: CGFloat = 0.5, _ y: CGFloat = 0.5) -> XCUICoordinate {
        var size = e.frame.size
        for _ in 0..<20 where size.width < 8 || size.height < 8 {
            print("The simulator says \(e.label) has the size \(size)")
            usleep(250_000)
            size = e.frame.size
        }
        return e.coordinate(withNormalizedOffset: .zero).withOffset(CGVector(dx: size.width * x, dy: size.height * y))
    }

    func press(_ e: XCUIElement, _ what: String, within: TimeInterval = 20) {
        see(e, what, within: within)
        spot(e).tap()
        sleep(2)
    }

    /// Scrolls the list in Settings until this is on the screen
    func reach(_ e: XCUIElement, _ what: String) {
        see(e, what)
        for _ in 0..<6 where e.frame.maxY > app.frame.height - 60 {
            app.coordinate(withNormalizedOffset: CGVector(dx: 0.4, dy: 0.75)).press(forDuration: 0.03, thenDragTo: app.coordinate(withNormalizedOffset: CGVector(dx: 0.4, dy: 0.5)), withVelocity: .slow, thenHoldForDuration: 0.3)
            sleep(1)
        }
    }

    /// Taps this and waits for what comes of it. It taps only once, because a tap that gets lost is a bug in the app.
    func press(_ e: XCUIElement, _ what: String, within: TimeInterval = 20, until next: XCUIElement, _ name: String) {
        press(e, what, within: within)
        see(next, name, within: 60)
    }

    /// The value can come as text or as a number
    func on(_ e: XCUIElement) -> Bool {
        e.value.map { "\($0)" } == "1"
    }

    /// Taps a switch and waits for the page to turn it on
    func turnOn(_ e: XCUIElement, _ what: String) {
        press(e, what)
        let from = Date()
        while !on(e), Date().timeIntervalSince(from) < 30 { usleep(500_000) }
        XCTAssertTrue(on(e), "Tapping \(what) doesn’t choose it. Its frame is \(e.frame)")
    }

    /// The average color at this place on the screen: red, green and blue, from 0 to 255
    func color(_ at: CGRect) -> [UInt8] {
        let screen = XCUIScreen.main.screenshot().image, k = screen.scale
        guard let part = screen.cgImage?.cropping(to: at.applying(CGAffineTransform(scaleX: k, y: k))) else { return [0, 0, 0] }
        var dot = [UInt8](repeating: 0, count: 4)
        dot.withUnsafeMutableBytes { bytes in
            let to = CGContext(data: bytes.baseAddress, width: 1, height: 1, bitsPerComponent: 8, bytesPerRow: 4, space: CGColorSpaceCreateDeviceRGB(), bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)
            to?.draw(part, in: CGRect(x: 0, y: 0, width: 1, height: 1))
        }
        return Array(dot[0...2])
    }

    /// Waits for a photo at this place on the screen. What hasn't loaded is gray.
    func photo(_ at: CGRect, _ what: String, within: TimeInterval = 30) {
        let from = Date()
        var c = color(at)
        while c.max()! - c.min()! <= 40, Date().timeIntervalSince(from) < within {
            sleep(1)
            c = color(at)
        }
        print("== \(what): \(c) after \(Int(Date().timeIntervalSince(from))) seconds")
        XCTAssertGreaterThan(c.max()! - c.min()!, 40, "\(what) is missing")
    }

    /// Where the photo being sorted is, if it's wider than it's tall
    let middle = CGRect(x: 60, y: 430, width: 280, height: 40)

    /// Swipes the photo the way a thumb does
    func swipe(_ dx: CGFloat, _ dy: CGFloat) {
        let from = app.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.42)), before = lost()
        func go() { from.press(forDuration: 0.03, thenDragTo: from.withOffset(CGVector(dx: dx, dy: dy)), withVelocity: .fast, thenHoldForDuration: 0); sleep(1) }
        go()
        // Only if the simulator itself lost the touch, and only once. See trace.js.
        if lost() > before { print("The simulator lost a swipe of \(dx), \(dy), so it goes again"); go() }
    }

    /// How many touches began and were taken back without ever moving
    func lost() -> Int {
        let note = app.staticTexts.matching(NSPredicate(format: "label BEGINSWITH %@", "Lost touches: ")).firstMatch
        return note.exists ? Int(note.label.split(separator: " ").last ?? "") ?? 0 : 0
    }

    /// A button with exactly this name. The space before a number may be missing.
    func exact(_ name: String) -> XCUIElement {
        pick([NSPredicate(format: "label MATCHES %@", name.replacingOccurrences(of: " ", with: " ?"))], app)
    }

    func expect(_ name: String) {
        see(exact(name), "“\(name)”")
    }

    /// Types and waits until all of it has arrived. A busy simulator can be several letters behind.
    func write(_ text: String, _ field: XCUIElement) {
        field.typeText(text)
        let all = XCTNSPredicateExpectation(predicate: NSPredicate(format: "value == %@", text), object: field)
        XCTAssertEqual(XCTWaiter().wait(for: [all], timeout: 30), .completed, "Typed \(text), but the field has \(String(describing: field.value))")
    }

    /// The tutorial: every step is done the way it says
    func tutorial() {
        let steps: [(String, () -> Void)] = [
            ("start", { self.press(self.exact("Start"), "Start") }),
            ("keep", { self.swipe(-170, 0) }),
            ("kept", { self.press(self.button("Bring all back"), "the button for the photo that was kept") }),
            ("skip", { self.swipe(170, 0) }),
            ("folder", { self.swipe(0, 190) }),
            ("undo", { self.press(self.button("Undo"), "Undo") }),
            ("folders", { self.press(self.exact("Next"), "Next") }),
            ("delete", { self.swipe(0, -190) }),
            ("home", { self.press(self.button("Home"), "Home") }),
            ("bin", { self.press(self.exact("To delete 1"), "To delete 1") }),
            ("erase", { self.press(self.button("Delete 1 file"), "Delete 1 file") }),
            ("last", { self.press(self.exact("Sort my files"), "Sort my files") }),
        ]
        for (i, step) in steps.enumerated() {
            let number = app.staticTexts.matching(NSPredicate(format: "label BEGINSWITH %@", "\(i + 1) / ")).firstMatch
            see(number, "step \(i + 1) of the tutorial, \(step.0)", within: 60)
            sleep(1)
            shot("tour-\(step.0)")
            step.1()
        }
    }

    /// The first start: allows the photos, sees the tutorial or skips it, chooses what to sort and lets the app read the photo library
    func readLibrary(tour: Bool) {
        app.launch()
        let allow = button("Allow Full Access", "Allow Access to All", on: system)
        see(exact("Continue"), "Continue", within: 300)
        sleep(2)
        shot("access")
        press(exact("Continue"), "Continue", until: allow, "the photo permission")
        shot("permission")
        press(allow, "the photo permission")
        if tour { tutorial() } else { press(button("Skip tutorial"), "Skip tutorial", within: 60) }
        see(button("Videos"), "the kinds to sort", within: 60)
        sleep(2)
        shot("start")
        turnOn(button("Videos"), "Videos")
        shot("chosen")
        press(button("Next"), "Next")
        let from = Date()
        see(button("Start sorting"), "Start sorting", within: 90)
        print("== The library was read in \(Int(Date().timeIntervalSince(from))) seconds")
    }

    /// Leaves a note for ios.yml and waits until it has done what the note says
    func note(_ name: String) {
        let file = URL(fileURLWithPath: out).appendingPathComponent(name)
        FileManager.default.createFile(atPath: file.path, contents: nil)
        for _ in 0..<300 where FileManager.default.fileExists(atPath: file.path) { sleep(1) }
    }

    /// iOS keeps the photo library in another program. ios.yml makes that one stop and takes the saved names and images away. Until it's back, nothing can show the photos, but Keepskip has to stay usable. Then they have to come by themselves.
    func test0Mute() {
        readLibrary(tour: false)
        press(button("Start sorting"), "Start sorting", until: exact("Keep"), "“Keep”")
        photo(middle, "The photo")
        sleep(3)
        app.terminate()
        note("mute")
        app.launch()
        press(button("Continue sorting", "Start sorting"), "Continue sorting", within: 180, until: exact("Keep"), "“Keep”")
        sleep(10)
        shot("mute")
        press(exact("Skip"), "Skip")
        expect("Skip 1")
        note("wake")
        photo(middle, "The photo after the library is back", within: 60)
        shot("wake")
        sleep(10)
    }

    func test1Sorting() {
        readLibrary(tour: true)
        sleep(2)
        shot("loaded")
        press(button("Start sorting"), "Start sorting", until: exact("Keep"), "“Keep”")
        photo(middle, "The first photo")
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
        press(button("All folders"), "All folders", until: button("New folder"), "New folder")
        photo(CGRect(x: 56, y: 618, width: 62, height: 14), "The photo in the folder")
        shot("folders")
        let name = app.textFields.firstMatch
        press(button("New folder"), "New folder", until: name, "the field for the folder’s name")
        write("Trip", name)
        shot("name")
        press(button("Create and add"), "Create and add")
        shot("trip")
    }

    /// Skips ahead to the video and plays it
    func test2Video() {
        app.launch()
        press(button("Continue sorting"), "Continue sorting", within: 180, until: exact("Keep"), "“Keep”")
        let length = app.staticTexts.matching(NSPredicate(format: "label MATCHES %@", "[0-9]+:[0-9][0-9]")).firstMatch
        for _ in 0..<30 where !length.exists { swipe(170, 0) }
        see(length, "the length of the video")
        shot("video")
        app.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.42)).tap()
        see(exact("Pause"), "Pause, so the video is playing")
        // The photo library sends the video's small picture first. Once the video plays, the time goes on.
        let time = app.sliders["Playback position"], from = Date()
        while !time.exists || ["", "0:00"].contains("\(time.value ?? "")"), Date().timeIntervalSince(from) < 90 { sleep(1) }
        let c = color(CGRect(x: 150, y: 330, width: 100, height: 80))
        print("== The video is at \(time.exists ? "\(time.value ?? "")" : "an unknown time") after \(Int(Date().timeIntervalSince(from))) seconds, and looks \(c)")
        shot("playing")
        XCTAssertFalse(!time.exists || ["", "0:00"].contains("\(time.value ?? "")"), "The video plays")
        XCTAssert(c[0] > 180 && c[2] < 130, "The video shows, and not its first picture") // Orange, see clip.swift
        press(exact("Back"), "Back")
        press(button("Home"), "Home")
        shot("home")
    }

    /// What a finger does in place of a mouse: holding a folder opens its menu, a swipe from the left edge goes back, and a dialog is pulled down to close
    func test2WithFingers() {
        let trip = button("Trip"), rename = button("Rename"), settings = button("Settings"), close = button("Close"), back = exact("Back")
        func drag(_ x: CGFloat, _ y: CGFloat, _ dx: CGFloat, _ dy: CGFloat) {
            let from = app.coordinate(withNormalizedOffset: .zero).withOffset(CGVector(dx: x, dy: y))
            from.press(forDuration: 0.03, thenDragTo: from.withOffset(CGVector(dx: dx, dy: dy)), withVelocity: .default, thenHoldForDuration: 0)
            sleep(2)
        }
        app.launch()
        see(trip, "the folder", within: 180)
        sleep(2)
        spot(trip, 0.5, 0).withOffset(CGVector(dx: 0, dy: -24)).press(forDuration: 1)
        see(rename, "the menu of the folder")
        shot("menu")
        app.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.2)).tap()
        sleep(1)
        XCTAssertFalse(rename.exists, "A tap outside closes the menu")
        press(trip, "the folder", until: button("More"), "More")
        drag(6, 420, 270, 8)
        see(settings, "Settings, after a swipe from the left edge of a folder")
        shot("edge")
        press(settings, "Settings", until: close, "Close")
        reach(button("Appearance"), "Appearance")
        press(button("Appearance"), "Appearance", until: back, "Back")
        for name in ["Flat", "Droplet"] { // Ink washes out after a long press too
            spot(button(name), 0.4, 0.4).press(forDuration: 0.9)
            sleep(3)
            let tile = button(name).frame, c = color(CGRect(x: tile.minX + 6, y: tile.maxY - 30, width: 14, height: 10))
            print("== \(name) after a long press: \(c)")
            shot("held-\(name)")
            XCTAssertGreaterThan(c.min()!, 120, "The ink stays on \(name)")
        }
        drag(12, 420, 270, 8)
        XCTAssertFalse(back.exists, "A swipe from the left edge goes back to the list")
        XCTAssertTrue(close.exists, "Settings stay open")
        shot("settings")
        drag(160, close.frame.midY, 4, 420)
        XCTAssertFalse(close.exists, "Pulling the title down closes Settings")
        press(settings, "Settings", until: close, "Close")
        reach(button("Appearance"), "Appearance")
        press(button("Appearance"), "Appearance", until: back, "Back")
        drag(200, 420, 4, 380)
        XCTAssertFalse(close.exists, "Pulling a list down from its top closes it too")
        shot("closed")
    }

    func test3Deleting() {
        app.launch()
        press(exact("To delete 2"), "To delete 2", within: 180, until: button("Delete 2 files"), "Delete 2 files")
        shot("bin")
        press(button("Delete 2 files"), "Delete 2 files", until: system.alerts.firstMatch, "the question about deleting")
        shot("ask")
        press(button("Don’t Allow", "Don't Allow", on: system), "Don’t Allow")
        shot("refused")
        press(button("Delete 2 files"), "Delete 2 files", until: button("Delete", on: system), "Delete")
        press(button("Delete", on: system), "Delete")
        sleep(2)
        shot("deleted")

        app.terminate()
        app.launch()
        see(button("Continue sorting"), "Continue sorting after opening the app again", within: 180)
        XCTAssertFalse(button("To delete").exists, "Nothing is left to delete")
        sleep(2)
        shot("again")

        // The folder is an album, so iOS asks before it goes
        press(button("Trip"), "the folder", until: button("More"), "More")
        shot("trip")
        press(button("More"), "More", until: button("Delete folder"), "Delete folder")
        press(button("Delete folder"), "Delete folder", until: button("Delete", on: system), "Delete, for the album")
        press(button("Delete", on: system), "Delete, for the album")
        sleep(2)
        shot("untripped")
        XCTAssertFalse(button("Trip").exists, "The folder is gone")
    }

    func test4Automatically() {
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

    /// Right after it starts, the app is at its busiest: photos arrive, folder names fade in, and new photos are looked for. Every tap has to count, at any moment of that, also on the buttons at the bottom, which slide up as the app opens.
    /// Holds one button after another while the workflow films the phone. The other runs skip it.
    func test9Film() throws {
        try XCTSkipUnless(ProcessInfo.processInfo.environment["FILM"] != nil, "Only for the film")
        let settings = button("Settings")
        func hold(_ e: XCUIElement) {
            if e.waitForExistence(timeout: 20) { spot(e, 0.4, 0.6).press(forDuration: 0.9) }
            sleep(1)
        }
        app.launch()
        see(settings, "Settings", within: 180)
        sleep(3)
        hold(settings)
        reach(button("Appearance"), "Appearance")
        for name in ["Appearance", "Flat", "Droplet", "Close"] { hold(button(name)) }
        hold(button("Continue sorting", "Start sorting"))
    }

    /// Comes back to the video many times over and opens it every time. Now and then it stayed black.
    func test8Video() throws {
        let how = ProcessInfo.processInfo.environment["VIDEO"]
        try XCTSkipUnless(how != nil, "Only in the runs for the video")
        let length = app.staticTexts.matching(NSPredicate(format: "label MATCHES %@", "[0-9]+:[0-9][0-9]")).firstMatch, time = app.sliders["Playback position"]
        func start() {
            app.launch()
            press(button("Continue sorting", "Start sorting"), "Continue sorting", within: 180, until: exact("Keep"), "“Keep”")
            for _ in 0..<30 where !length.exists { swipe(170, 0) }
            see(length, "the length of the video")
        }
        readLibrary(tour: false)
        press(button("Start sorting"), "Start sorting", until: exact("Keep"), "“Keep”")
        press(button("Home"), "Home", until: button("Settings"), "Settings")
        if how == "hold" { // The card shows a still picture, and the video only plays once it's open
            press(button("Settings"), "Settings", until: button("Close"), "Close")
            reach(button("Autoplay videos"), "Autoplay videos")
            press(button("Autoplay videos"), "Autoplay videos")
            shot("hold")
            press(button("Close"), "Close")
        }
        start()
        let from = Date()
        var round = 0, black = 0
        while Date().timeIntervalSince(from) < 13 * 60 {
            round += 1
            usleep(UInt32.random(in: 300_000...1_500_000))
            app.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.42)).tap()
            var c: [UInt8] = [0, 0, 0]
            let tapped = Date()
            repeat { usleep(400_000); c = color(CGRect(x: 150, y: 330, width: 100, height: 80)) } while !(c[0] > 180 && c[2] < 130) && Date().timeIntervalSince(tapped) < 9
            let shows = c[0] > 180 && c[2] < 130
            print("== Round \(round): \(shows ? "shows" : "BLACK") at \(time.exists ? "\(time.value ?? "")" : "no time"), \(c), after \(String(format: "%.1f", Date().timeIntervalSince(tapped))) s")
            if !shows {
                black += 1
                shot("black\(round)")
                note("stuck")
                app.terminate()
                start()
                continue
            }
            press(exact("Back"), "Back")
            swipe(170, 0)
            press(button("Undo"), "Undo")
            see(length, "the length of the video, after Undo")
        }
        print("== Black in \(black) of \(round) rounds, \(how ?? "")")
        XCTAssertEqual(black, 0, "The video stayed black")
    }

    func test5Taps() {
        let settings = button("Settings"), close = button("Close"), low = button("To delete", "Continue sorting", "Start sorting")
        var lost: [String] = [], all = 0
        func appear(_ e: XCUIElement, _ what: String) { // Waiting the usual way only looks once a second
            let from = Date()
            while !e.exists, Date().timeIntervalSince(from) < 180 { usleep(20_000) }
            see(e, what, within: 1)
        }
        func tap(_ e: XCUIElement, _ what: String, after: UInt32, at: CGVector? = nil, _ worked: () -> Bool) {
            app.launch()
            appear(e, what)
            usleep(after * 1000)
            if let at { app.coordinate(withNormalizedOffset: .zero).withOffset(at).tap() } else { spot(e).tap() }
            all += 1
            if worked() { return }
            lost.append("\(what) after \(after) ms")
            shot("lost\(all)")
        }
        for after: UInt32 in [0, 350, 700, 1050, 1400, 1750, 2100, 2450] {
            tap(settings, "Settings", after: after) { close.waitForExistence(timeout: 30) }
        }
        app.launch()
        see(settings, "Settings", within: 180)
        if low.waitForExistence(timeout: 5) {
            print("== The button at the bottom is first at \((0..<8).map { _ in Int(low.frame.midY) }), \(Int(low.frame.height)) tall")
            let there = CGVector(dx: low.frame.midX, dy: low.frame.midY)
            func gone() -> Bool {
                let from = Date()
                while settings.exists, Date().timeIntervalSince(from) < 30 { usleep(300_000) }
                return !settings.exists
            }
            for after: UInt32 in [0, 0, 200] { tap(low, "the button at the bottom", after: after, gone) }
            // Finding the button again takes the test half a second. Without that, the tap comes while the button is still sliding up, and while the page is at its busiest.
            for after: UInt32 in [0, 0, 100, 200, 300, 450, 600, 750, 900, 1100, 1300] { tap(low, "the place of the button at the bottom", after: after, at: there, gone) }
        }
        print("== Taps right after the start: \(all - lost.count) of \(all) counted")
        XCTAssertTrue(lost.isEmpty, "These taps got lost: \(lost)")
    }
}
