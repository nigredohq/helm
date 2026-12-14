// winwatch: start an editor and time how long its first window takes to appear.
//
// Usage:
//   winwatch permission
//   winwatch launch [--title <substring>] [--timeout <seconds>] -- <program> [args...]
//
// `launch` starts the program, then checks the window list every millisecond
// for an on-screen, normal-level window owned by the program's process. It
// prints one JSON line and exits. The program keeps running, so the caller
// can read its memory and then quit it.
//
// With --title, it also waits until a window title contains the substring.
// Window titles of other apps are visible only when the terminal running this
// has Screen Recording permission. `permission` prints whether it does.

import CoreGraphics
import Foundation

func now() -> UInt64 { DispatchTime.now().uptimeNanoseconds }

func emit(_ object: [String: Any]) {
    let data = try! JSONSerialization.data(withJSONObject: object, options: [.sortedKeys])
    FileHandle.standardOutput.write(data)
    FileHandle.standardOutput.write("\n".data(using: .utf8)!)
}

func fail(_ message: String) -> Never {
    FileHandle.standardError.write("winwatch: \(message)\n".data(using: .utf8)!)
    exit(2)
}

/// Every process in the tree rooted at `root`, found by asking `ps` once.
func processTree(root: pid_t) -> Set<pid_t> {
    let ps = Process()
    ps.executableURL = URL(fileURLWithPath: "/bin/ps")
    ps.arguments = ["-A", "-o", "pid=,ppid="]
    let pipe = Pipe()
    ps.standardOutput = pipe
    try? ps.run()
    let data = pipe.fileHandleForReading.readDataToEndOfFile()
    ps.waitUntilExit()
    var children: [pid_t: [pid_t]] = [:]
    for line in String(decoding: data, as: UTF8.self).split(separator: "\n") {
        let parts = line.split(separator: " ").compactMap { pid_t($0) }
        if parts.count == 2 { children[parts[1], default: []].append(parts[0]) }
    }
    var tree: Set<pid_t> = [root]
    var stack = [root]
    while let pid = stack.popLast() {
        for child in children[pid] ?? [] where !tree.contains(child) {
            tree.insert(child)
            stack.append(child)
        }
    }
    return tree
}

struct Seen {
    var window = false
    var title: String?
}

/// Looks for a normal window, at least 100 x 100 points, owned by one of `pids`.
func look(pids: Set<pid_t>, title: String?) -> Seen {
    var seen = Seen()
    guard let list = CGWindowListCopyWindowInfo([.optionOnScreenOnly, .excludeDesktopElements], kCGNullWindowID) as? [[String: Any]] else {
        return seen
    }
    for info in list {
        guard let owner = info[kCGWindowOwnerPID as String] as? pid_t, pids.contains(owner) else { continue }
        guard (info[kCGWindowLayer as String] as? Int) == 0 else { continue }
        if let bounds = info[kCGWindowBounds as String] as? [String: Any],
           let w = bounds["Width"] as? Double, let h = bounds["Height"] as? Double,
           w < 100 || h < 100 {
            continue
        }
        seen.window = true
        if let want = title, let name = info[kCGWindowName as String] as? String, name.contains(want) {
            seen.title = name
        }
    }
    return seen
}

let args = Array(CommandLine.arguments.dropFirst())
guard let command = args.first else { fail("usage: winwatch permission | launch [--title s] [--timeout s] -- program [args...]") }

if command == "permission" {
    emit(["screen_recording": CGPreflightScreenCaptureAccess()])
    exit(0)
}
guard command == "launch" else { fail("unknown command \(command)") }

var title: String?
var timeout = 60.0
var rest = Array(args.dropFirst())
while let flag = rest.first, flag != "--" {
    rest.removeFirst()
    guard let value = rest.first else { fail("\(flag) needs a value") }
    rest.removeFirst()
    switch flag {
    case "--title": title = value
    case "--timeout": timeout = Double(value) ?? timeout
    default: fail("unknown flag \(flag)")
    }
}
guard rest.first == "--", rest.count >= 2 else { fail("missing -- <program>") }
rest.removeFirst()

let child = Process()
child.executableURL = URL(fileURLWithPath: rest[0])
child.arguments = Array(rest.dropFirst())
child.standardOutput = FileHandle.nullDevice
child.standardError = FileHandle.nullDevice

let start = now()
do { try child.run() } catch { fail("could not start \(rest[0]): \(error)") }
let pid = child.processIdentifier

var result: [String: Any] = ["pid": Int(pid)]
var windowAt: UInt64?
var titleAt: UInt64?
var pids: Set<pid_t> = [pid]
var lastTreeScan = start
let deadline = start + UInt64(timeout * 1e9)

while now() < deadline {
    // Most editors own their windows in the launched process. Rescan the tree
    // every 100 ms in case one hands its window to a child.
    if now() - lastTreeScan > 100_000_000 {
        pids = processTree(root: pid)
        lastTreeScan = now()
    }
    let seen = look(pids: pids, title: windowAt == nil || title != nil ? title : nil)
    let t = now()
    if seen.window && windowAt == nil { windowAt = t }
    if let name = seen.title, titleAt == nil {
        titleAt = t
        result["window_title"] = name
    }
    if windowAt != nil && (title == nil || titleAt != nil) { break }
    if !child.isRunning && windowAt == nil {
        result["exited_without_window"] = true
        result["exit_status"] = Int(child.terminationStatus)
        break
    }
    usleep(1000)
}

if let w = windowAt { result["window_ms"] = Double(w - start) / 1e6 }
if let t = titleAt { result["title_ms"] = Double(t - start) / 1e6 }
if windowAt == nil && result["exited_without_window"] == nil { result["timed_out"] = true }
if title != nil && titleAt == nil && windowAt != nil { result["title_timed_out"] = true }
result["screen_recording"] = CGPreflightScreenCaptureAccess()
emit(result)
exit(0)
