// clip.swift <file>: writes a sample video of 20 seconds. It is blue for less than a second and orange after that, so a picture of its beginning can't pass for a video that plays.
import AVFoundation

let (w, h, fps) = (720, 1280, 30), last = 20 * fps
let file = URL(fileURLWithPath: CommandLine.arguments[1])
let writer = try AVAssetWriter(outputURL: file, fileType: .mp4)
let track = AVAssetWriterInput(mediaType: .video, outputSettings: [AVVideoCodecKey: AVVideoCodecType.h264, AVVideoWidthKey: w, AVVideoHeightKey: h])
let frames = AVAssetWriterInputPixelBufferAdaptor(assetWriterInput: track, sourcePixelBufferAttributes: [
    kCVPixelBufferPixelFormatTypeKey as String: kCVPixelFormatType_32BGRA, kCVPixelBufferWidthKey as String: w, kCVPixelBufferHeightKey as String: h,
])
writer.add(track)
guard writer.startWriting() else { fatalError("\(String(describing: writer.error))") }
writer.startSession(atSourceTime: .zero)
for i in 0..<last {
    while !track.isReadyForMoreMediaData { usleep(2000) }
    var made: CVPixelBuffer?
    CVPixelBufferPoolCreatePixelBuffer(nil, frames.pixelBufferPool!, &made)
    let frame = made!
    CVPixelBufferLockBaseAddress(frame, [])
    let top = CVPixelBufferGetBaseAddress(frame)!, row = CVPixelBufferGetBytesPerRow(frame)
    var color: UInt32 = i < 24 ? 0xFF3C_6EE6 : 0xFFE6_783C, white: UInt32 = 0xFFFF_FFFF
    for y in 0..<h { memset_pattern4(top + y * row, &color, w * 4) }
    for y in 0..<60 { memset_pattern4(top + y * row, &white, (i + 1) * w / last * 4) } // A bar that grows, so every frame is different
    CVPixelBufferUnlockBaseAddress(frame, [])
    guard frames.append(frame, withPresentationTime: CMTime(value: CMTimeValue(i), timescale: CMTimeScale(fps))) else { fatalError("\(String(describing: writer.error))") }
}
track.markAsFinished()
let done = DispatchSemaphore(value: 0)
writer.finishWriting { done.signal() }
done.wait()
guard writer.status == .completed else { fatalError("\(String(describing: writer.error))") }
