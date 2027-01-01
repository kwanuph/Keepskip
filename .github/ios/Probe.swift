// Asks iOS for a few photos, a name and a new album, and writes down how long each took. Without Keepskip, this tells whether the simulator's photo library answers at all.
import Photos
import UIKit

private let out = FileManager.default.urls(for: .documentDirectory, in: .userDomainMask)[0].appendingPathComponent("probe.txt")
private let lock = NSLock()

private func write(_ line: String) {
    lock.lock()
    defer { lock.unlock() }
    let old = (try? String(contentsOf: out, encoding: .utf8)) ?? ""
    try? (old + line + "\n").write(to: out, atomically: true, encoding: .utf8)
}

/// Runs on a thread of its own, as it may never come back
private func time(_ name: String, _ work: @escaping () -> String) {
    write("asks \(name)")
    Thread.detachNewThread {
        let from = Date()
        let what = work()
        write("done \(name) \(what) \(String(format: "%.2f", Date().timeIntervalSince(from))) s")
    }
}

private func image(_ a: PHAsset, _ side: CGFloat) -> String {
    let with = PHImageRequestOptions()
    with.isSynchronous = true
    with.deliveryMode = .highQualityFormat
    with.resizeMode = .exact
    var size = "none"
    PHImageManager.default().requestImage(for: a, targetSize: CGSize(width: side, height: side), contentMode: .aspectFit, options: with) { i, _ in
        if let i { size = "\(Int(i.size.width))x\(Int(i.size.height))" }
    }
    return size
}

private func album() -> String {
    do {
        try PHPhotoLibrary.shared().performChangesAndWait { _ = PHAssetCollectionChangeRequest.creationRequestForAssetCollection(withTitle: "Probe") }
        return "made"
    } catch { return "\(error)" }
}

private func start() {
    try? FileManager.default.removeItem(at: out)
    write("status \(PHPhotoLibrary.authorizationStatus(for: .readWrite).rawValue)")
    Thread.detachNewThread {
        let all = PHAsset.fetchAssets(with: nil)
        write("count \(all.count)")
        guard all.count > 1 else { return }
        let first = all.object(at: 0), last = all.object(at: all.count - 1)
        time("name") { PHAssetResource.assetResources(for: first).first?.originalFilename ?? "none" }
        time("small") { image(first, 320) }
        time("large") { image(last, 1600) }
        time("album") { album() }
    }
}

@main
final class Probe: UIResponder, UIApplicationDelegate {
    func application(_ app: UIApplication, didFinishLaunchingWithOptions options: [UIApplication.LaunchOptionsKey: Any]?) -> Bool {
        start()
        return true
    }
}
