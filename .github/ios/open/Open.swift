// Looking for a hang that came once in about fourteen starts: the app was connected to the photo library, but no photo ever arrived. Opens the app over and over and looks at two photos each time. For open.yml only.
import XCTest

extension Check {
    func test5Open() {
        var bad = 0
        for n in 1...25 {
            app.terminate()
            app.launch()
            press(exact("To delete 2"), "To delete 2", within: 180, until: button("Delete 2 files"), "Delete 2 files")
            let at = CGRect(x: 60, y: 250, width: 280, height: 100), from = Date()
            var c = color(at)
            while c.max()! - c.min()! <= 40, Date().timeIntervalSince(from) < 25 {
                sleep(1)
                c = color(at)
            }
            let there = c.max()! - c.min()! > 40
            print("== Start \(n): \(there ? "photos" : "NO PHOTOS") after \(Int(Date().timeIntervalSince(from))) seconds, \(c)")
            if there { continue }
            bad += 1
            shot("stuck\(n)")
            note("stuck")
            shot("later\(n)")
            if bad == 3 { break }
        }
        XCTAssertEqual(bad, 0, "Starts without photos")
    }
}
