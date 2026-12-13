// A real file drop receiver. Do not copy, open or grant access to the dropped app.
import AppKit

let pid = Int32(CommandLine.arguments[1])!
let expected = URL(fileURLWithPath: CommandLine.arguments[2]).resolvingSymlinksInPath().path
final class Receiver: NSView {
    var inside = false
    override func draggingEntered(_ sender: NSDraggingInfo) -> NSDragOperation {
        inside = true
        return .copy
    }
    override func draggingExited(_ sender: NSDraggingInfo?) { inside = false }
    override func performDragOperation(_ sender: NSDraggingInfo) -> Bool {
        let urls = sender.draggingPasteboard.readObjects(
            forClasses: [NSURL.self], options: [.urlReadingFileURLsOnly: true]) as? [URL] ?? []
        let paths = urls.map { $0.resolvingSymlinksInPath().path }
        print("Permission panel dropped", paths)
        let matches = paths == [expected] && FileManager.default.isExecutableFile(
            atPath: paths[0] + "/Contents/MacOS/pero-computer")
        DispatchQueue.main.async { exit(matches ? 0 : 1) }
        return true
    }
}

func windows() -> [[String: Any]] {
    CGWindowListCopyWindowInfo([.optionOnScreenOnly, .excludeDesktopElements], 0) as! [[String: Any]]
}
func frame(_ window: [String: Any]) -> CGRect {
    CGRect(dictionaryRepresentation: window["kCGWindowBounds"] as! CFDictionary)!
}
func top(_ point: CGPoint) -> Int? {
    for w in windows() where frame(w).contains(point) {
        // The cursor can remain over the receiver after a previous run.
        if w["kCGWindowLayer"] as? Int32 == CGWindowLevelForKey(.cursorWindow) { continue }
        // Dock owns a transparent, screen-sized tracking window.
        if w["kCGWindowOwnerName"] as? String == "Dock" && w["kCGWindowName"] as? String == "Dock" { continue }
        if (w["kCGWindowAlpha"] as? Double ?? 1) > 0 { return w["kCGWindowNumber"] as? Int }
    }
    return nil
}

let app = NSApplication.shared
app.setActivationPolicy(.accessory)
let deadline = Date().addingTimeInterval(5)
var panel: [String: Any]?
repeat {
    panel = windows().first { w in
        w["kCGWindowOwnerPID"] as? Int32 == pid && w["kCGWindowLayer"] as? Int == 3
            && frame(w).size == CGSize(width: 404, height: 252)
    }
    if panel != nil { break }
    RunLoop.current.run(until: Date().addingTimeInterval(0.04))
} while Date() < deadline
guard let panel, let number = panel["kCGWindowNumber"] as? Int else { print("Missing permission panel"); exit(1) }
let origin = frame(panel).origin
let start = CGPoint(x: origin.x + 58, y: origin.y + 84)
let end = CGPoint(x: origin.x - 144, y: start.y)
let rect = NSRect(x: end.x - 100, y: NSScreen.screens[0].frame.height - end.y - 65, width: 200, height: 130)
let window = NSWindow(contentRect: rect, styleMask: [.titled], backing: .buffered, defer: false)
let receiver = Receiver(frame: window.contentView!.bounds)
receiver.registerForDraggedTypes([.fileURL])
window.title = "Pero drop test"
window.contentView = receiver
window.level = .floating
window.collectionBehavior = [.canJoinAllApplications, .ignoresCycle]
window.orderFrontRegardless()
var step = 0
Timer.scheduledTimer(withTimeInterval: 0.04, repeats: true) { timer in
    if step == 0 && (top(start) != number || top(end) != window.windowNumber) { return }
    let point = CGPoint(x: start.x + (end.x - start.x) * CGFloat(step) / 22, y: start.y)
    let type: CGEventType = step == 0 ? .leftMouseDown : (step == 22 ? .leftMouseUp : .leftMouseDragged)
    if type == .leftMouseUp && !receiver.inside {
        for down in [true, false] {
            CGEvent(keyboardEventSource: nil, virtualKey: 53, keyDown: down)?.postToPid(pid)
        }
    }
    let event = CGEvent(mouseEventSource: nil, mouseType: type, mouseCursorPosition: point, mouseButton: .left)!
    event.setIntegerValueField(.mouseEventClickState, value: 1)
    if type == .leftMouseUp && !receiver.inside {
        event.postToPid(pid)
    } else {
        event.post(tap: .cghidEventTap)
    }
    step += 1
    if step > 22 { timer.invalidate() }
}
Timer.scheduledTimer(withTimeInterval: 5, repeats: false) { _ in print("No file received at drag step", step, "of 23"); exit(1) }
app.run()
