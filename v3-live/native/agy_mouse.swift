import Foundation
import CoreGraphics
import ApplicationServices

func usage() -> Never {
    let msg = """
    Usage:
      agy-mouse move <x> <y>
      agy-mouse click <x> <y> [left|right|double]
      agy-mouse drag <x1> <y1> <x2> <y2>
      agy-mouse scroll <dy> [dx]
      agy-mouse pos
    """
    fputs(msg + "\n", stderr)
    exit(1)
}

func postMouse(_ type: CGEventType, at point: CGPoint, button: CGMouseButton = .left, clickCount: Int64 = 1) {
    guard let ev = CGEvent(mouseEventSource: nil, mouseType: type, mouseCursorPosition: point, mouseButton: button) else {
        fputs("{\"error\":\"failed to create CGEvent\"}\n", stderr)
        exit(1)
    }
    ev.setIntegerValueField(.mouseEventClickState, value: clickCount)
    ev.post(tap: .cghidEventTap)
}

let args = CommandLine.arguments
guard args.count >= 2 else { usage() }
let cmd = args[1]
let t0 = CFAbsoluteTimeGetCurrent()

switch cmd {
case "pos":
    let loc = CGEvent(source: nil)?.location ?? .zero
    let ms = (CFAbsoluteTimeGetCurrent() - t0) * 1000.0
    print(String(format: "{\"ok\":true,\"x\":%.1f,\"y\":%.1f,\"elapsed_ms\":%.3f}", loc.x, loc.y, ms))

case "move":
    guard args.count >= 4, let x = Double(args[2]), let y = Double(args[3]) else { usage() }
    postMouse(.mouseMoved, at: CGPoint(x: x, y: y))
    let ms = (CFAbsoluteTimeGetCurrent() - t0) * 1000.0
    print(String(format: "{\"ok\":true,\"cmd\":\"move\",\"x\":%.1f,\"y\":%.1f,\"elapsed_ms\":%.3f}", x, y, ms))

case "click":
    guard args.count >= 4, let x = Double(args[2]), let y = Double(args[3]) else { usage() }
    let mode = args.count >= 5 ? args[4].lowercased() : "left"
    let pt = CGPoint(x: x, y: y)
    postMouse(.mouseMoved, at: pt)
    if mode == "right" {
        postMouse(.rightMouseDown, at: pt, button: .right)
        postMouse(.rightMouseUp, at: pt, button: .right)
    } else if mode == "double" {
        postMouse(.leftMouseDown, at: pt, button: .left, clickCount: 1)
        postMouse(.leftMouseUp, at: pt, button: .left, clickCount: 1)
        postMouse(.leftMouseDown, at: pt, button: .left, clickCount: 2)
        postMouse(.leftMouseUp, at: pt, button: .left, clickCount: 2)
    } else {
        postMouse(.leftMouseDown, at: pt, button: .left)
        postMouse(.leftMouseUp, at: pt, button: .left)
    }
    let ms = (CFAbsoluteTimeGetCurrent() - t0) * 1000.0
    print(String(format: "{\"ok\":true,\"cmd\":\"click\",\"mode\":\"%@\",\"x\":%.1f,\"y\":%.1f,\"elapsed_ms\":%.3f}", mode, x, y, ms))

case "drag":
    guard args.count >= 6,
          let x1 = Double(args[2]), let y1 = Double(args[3]),
          let x2 = Double(args[4]), let y2 = Double(args[5]) else { usage() }
    let p1 = CGPoint(x: x1, y: y1)
    let p2 = CGPoint(x: x2, y: y2)
    postMouse(.mouseMoved, at: p1)
    postMouse(.leftMouseDown, at: p1)
    postMouse(.leftMouseDragged, at: p2)
    postMouse(.leftMouseUp, at: p2)
    let ms = (CFAbsoluteTimeGetCurrent() - t0) * 1000.0
    print(String(format: "{\"ok\":true,\"cmd\":\"drag\",\"elapsed_ms\":%.3f}", ms))

case "scroll":
    guard args.count >= 3, let dy = Int32(args[2]) else { usage() }
    let dx: Int32 = args.count >= 4 ? (Int32(args[3]) ?? 0) : 0
    if let ev = CGEvent(scrollWheelEvent2Source: nil, units: .line, wheelCount: 2, wheel1: dy, wheel2: dx, wheel3: 0) {
        ev.post(tap: .cghidEventTap)
    }
    let ms = (CFAbsoluteTimeGetCurrent() - t0) * 1000.0
    print(String(format: "{\"ok\":true,\"cmd\":\"scroll\",\"dy\":%d,\"dx\":%d,\"elapsed_ms\":%.3f}", dy, dx, ms))

default:
    usage()
}
