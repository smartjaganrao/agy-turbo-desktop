import AppKit
import Foundation

// Usage:
//   agy-screen-info
//   agy-screen-info <u: 0..1> <v: 0..1> <left> <top> <width> <height>
guard let screen = NSScreen.main else {
    fputs("{\"error\":\"no main screen\"}\n", stderr)
    exit(1)
}

let frame = screen.frame
let scale = screen.backingScaleFactor
let logicalW = Int(frame.width.rounded())
let logicalH = Int(frame.height.rounded())
let backingW = Int((frame.width * scale).rounded())
let backingH = Int((frame.height * scale).rounded())

let args = CommandLine.arguments
if args.count == 7,
   let u = Double(args[1]),
   let v = Double(args[2]),
   let left = Double(args[3]),
   let top = Double(args[4]),
   let width = Double(args[5]),
   let height = Double(args[6]) {
    let clampedU = min(max(u, 0.0), 1.0)
    let clampedV = min(max(v, 0.0), 1.0)
    let sx = Int((left + clampedU * width).rounded())
    let sy = Int((top + clampedV * height).rounded())
    print("{\"logical_w\":\(logicalW),\"logical_h\":\(logicalH),\"backing_w\":\(backingW),\"backing_h\":\(backingH),\"scale\":\(scale),\"screen_x\":\(sx),\"screen_y\":\(sy)}")
} else {
    print("{\"logical_w\":\(logicalW),\"logical_h\":\(logicalH),\"backing_w\":\(backingW),\"backing_h\":\(backingH),\"scale\":\(scale)}")
}
