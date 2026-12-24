import Foundation
import ScreenCaptureKit
import CoreGraphics
import ImageIO
import UniformTypeIdentifiers

// Zero-disk-write ScreenCaptureKit single-frame JPEG capture to stdout.
// Usage: agy-capture [quality 0.1..1.0] [width]
let quality = CommandLine.arguments.count >= 2 ? (Double(CommandLine.arguments[1]) ?? 0.65) : 0.65
let maxWidth = CommandLine.arguments.count >= 3 ? (Int(CommandLine.arguments[2]) ?? 1280) : 1280

let sema = DispatchSemaphore(value: 0)
var exitCode: Int32 = 1

Task {
    do {
        let content = try await SCShareableContent.excludingDesktopWindows(false, onScreenWindowsOnly: true)
        guard let display = content.displays.first else {
            fputs("{\"error\":\"no display found\"}\n", stderr)
            sema.signal()
            return
        }
        let filter = SCContentFilter(display: display, excludingWindows: [])
        let config = SCStreamConfiguration()
        let scale = min(1.0, Double(maxWidth) / Double(display.width))
        config.width = Int(Double(display.width) * scale)
        config.height = Int(Double(display.height) * scale)
        config.showsCursor = true

        let image = try await SCScreenshotManager.captureImage(contentFilter: filter, configuration: config)
        let data = NSMutableData()
        guard let dest = CGImageDestinationCreateWithData(data as CFMutableData, UTType.jpeg.identifier as CFString, 1, nil) else {
            fputs("{\"error\":\"failed to create JPEG destination\"}\n", stderr)
            sema.signal()
            return
        }
        let options: [CFString: Any] = [kCGImageDestinationLossyCompressionQuality: quality]
        CGImageDestinationAddImage(dest, image, options as CFDictionary)
        guard CGImageDestinationFinalize(dest) else {
            fputs("{\"error\":\"JPEG finalize failed\"}\n", stderr)
            sema.signal()
            return
        }
        FileHandle.standardOutput.write(data as Data)
        exitCode = 0
    } catch {
        fputs("{\"error\":\"\(error.localizedDescription)\"}\n", stderr)
    }
    sema.signal()
}

sema.wait()
exit(exitCode)
