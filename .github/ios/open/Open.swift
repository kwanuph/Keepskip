// Looking for a hang that comes once in a dozen starts: the app is connected to the photo library, but no photo arrives for a long time. Opens the app over and over, looks at two photos each time and leaves a note when they're late. For open.yml only.
import XCTest

extension Check {
    func test5Open() {
        var late = 0
        for n in 1...25 where late < 4 {
            app.terminate()
            app.launch()
            press(exact("To delete 2"), "To delete 2", within: 180, until: button("Delete 2 files"), "Delete 2 files")
            let at = CGRect(x: 60, y: 250, width: 280, height: 100), from = Date(), past = { Int(Date().timeIntervalSince(from)) }
            var c = color(at), told = false
            while c.max()! - c.min()! <= 40, past() < 150 {
                if past() > 7, !told {
                    told = true
                    late += 1
                    note("stuck")
                }
                sleep(1)
                c = color(at)
            }
            print("== Start \(n): \(c.max()! - c.min()! > 40 ? "photos" : "NO PHOTOS") after \(past()) seconds")
            if told { shot("late\(n)") }
        }
        XCTAssertEqual(late, 0, "Starts with late photos")
    }
}
