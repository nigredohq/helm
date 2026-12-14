// winwatch: start an editor, time its first window, and sample its process tree.
//
// Usage:
//   winwatch permission
//   winwatch quit <pid>
//   winwatch launch [--title <substring>] [--timeout <seconds>] [--samples <file>] -- <program> [args...]
//
// `launch` starts the program, then checks the window list every millisecond
// for an on-screen, normal-level window owned by the program's process tree.
// It prints one JSON line when the window (and, with --title, a window title
// that contains the substring) appears, or when it gives up.
//
// Without --samples it exits after that line and the program keeps running.
// With --samples it also samples the program's process tree every 100 ms from
// the moment the program starts, one JSON line per sample, and keeps going
// after the result line until it gets SIGTERM or every process in the tree
// has exited. A sample is
//
//   {"t": seconds since start, "fp": footprint bytes, "rss": resident bytes,
//    "cpu": CPU seconds, "load": 1-minute load average, "pids": [live pids]}
//
// fp and rss add up the live processes of the tree at that instant. cpu adds
// up every process the tree has ever had, so a helper that exited keeps the
// CPU time it used, as last read. The tree is the launched process and every
// descendant; a process stays in it after its parent exits.
//
// `quit` sends the quit Apple event to a running app, as Cmd-Q does.
//
// Window titles of other apps are visible only when the terminal running this
// has Screen Recording permission. `permission` prints whether it does.
//
// The sampler follows the method of RSCode's port/tools/bench-memory.swift
// (https://github.com/rokartur/rscode, Apache-2.0): proc_pid_rusage on every
// process of the tree, keyed by pid and start time so a reused pid isn't
// counted as the same process.

import AppKit
import CoreGraphics
import Darwin
import Foundation

func now() -> UInt64 { DispatchTime.now().uptimeNanoseconds }

func emit(_ object: [String: Any], to handle: FileHandle = .standardOutput) {
    let data = try! JSONSerialization.data(withJSONObject: object, options: [.sortedKeys])
    handle.write(data)
    handle.write("\n".data(using: .utf8)!)
}

func fail(_ message: String) -> Never {
    FileHandle.standardError.write("winwatch: \(message)\n".data(using: .utf8)!)
    exit(2)
}

// ------------------------------------------------------------ processes

struct ProcessKey: Hashable {
    let pid: pid_t
    let start: UInt64
}

struct Listed {
    let key: ProcessKey
    let parent: pid_t
    let zombie: Bool
}

/// Every process on the machine, from one sysctl call.
func listProcesses() -> [Listed] {
    var mib: [Int32] = [CTL_KERN, KERN_PROC, KERN_PROC_ALL, 0]
    var size = 0
    guard sysctl(&mib, 4, nil, &size, nil, 0) == 0 else { return [] }
    // Processes can start between the two calls: leave room for 64 more.
    size += 64 * MemoryLayout<kinfo_proc>.stride
    var procs = [kinfo_proc](repeating: kinfo_proc(), count: size / MemoryLayout<kinfo_proc>.stride)
    guard sysctl(&mib, 4, &procs, &size, nil, 0) == 0 else { return [] }
    return procs.prefix(size / MemoryLayout<kinfo_proc>.stride).map { proc in
        let start = proc.kp_proc.p_un.__p_starttime
        return Listed(
            key: ProcessKey(pid: proc.kp_proc.p_pid, start: UInt64(start.tv_sec) * 1_000_000 + UInt64(start.tv_usec)),
            parent: proc.kp_eproc.e_ppid,
            zombie: proc.kp_proc.p_stat == SZOMB)
    }
}

struct Usage {
    let footprint: UInt64
    let resident: UInt64
    let cpuSeconds: Double
}

let timebase: Double = {
    var info = mach_timebase_info_data_t()
    mach_timebase_info(&info)
    return Double(info.numer) / Double(info.denom)
}()

/// Footprint, resident size and CPU time of one process. Works on zombies
/// too: the kernel keeps their rusage until the parent reaps them.
func readUsage(_ pid: pid_t) -> Usage? {
    var info = rusage_info_v4()
    let status = withUnsafeMutablePointer(to: &info) {
        $0.withMemoryRebound(to: rusage_info_t?.self, capacity: 1) { proc_pid_rusage(pid, RUSAGE_INFO_V4, $0) }
    }
    guard status == 0 else { return nil }
    // ri_user_time and ri_system_time are in Mach absolute time units.
    let cpu = Double(info.ri_user_time + info.ri_system_time) * timebase / 1e9
    return Usage(footprint: info.ri_phys_footprint, resident: info.ri_resident_size, cpuSeconds: cpu)
}

/// The launched process and its descendants, kept from scan to scan.
struct Tree {
    var members: Set<ProcessKey> = []
    var cpu: [ProcessKey: Double] = [:]
    let root: pid_t

    /// One scan: updates membership, returns the live sums and the live pids.
    mutating func scan() -> (footprint: UInt64, resident: UInt64, pids: [pid_t]) {
        let listed = listProcesses()
        if members.isEmpty, let rootEntry = listed.first(where: { $0.key.pid == root }) {
            members.insert(rootEntry.key)
        }
        let live = Set(listed.map(\.key))
        members = members.intersection(live)
        var grew = true
        while grew {
            grew = false
            let parents = Set(members.map(\.pid))
            for process in listed where !members.contains(process.key) && parents.contains(process.parent) {
                members.insert(process.key)
                grew = true
            }
        }
        let zombies = Set(listed.filter(\.zombie).map(\.key))
        var footprint: UInt64 = 0
        var resident: UInt64 = 0
        var pids: [pid_t] = []
        for key in members {
            guard let usage = readUsage(key.pid) else { continue }
            cpu[key] = max(cpu[key] ?? 0, usage.cpuSeconds)
            // A zombie keeps its last numbers until reaped, but its memory is already free.
            if zombies.contains(key) { continue }
            footprint += usage.footprint
            resident += usage.resident
            pids.append(key.pid)
        }
        return (footprint, resident, pids.sorted())
    }

    var totalCPU: Double { cpu.values.reduce(0, +) }
}

/// Every process in the tree rooted at `root`, for the window check.
func processTree(root: pid_t) -> Set<pid_t> {
    var children: [pid_t: [pid_t]] = [:]
    for process in listProcesses() { children[process.parent, default: []].append(process.key.pid) }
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

// ------------------------------------------------------------ windows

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

// ------------------------------------------------------------ commands

let args = Array(CommandLine.arguments.dropFirst())
guard let command = args.first else {
    fail("usage: winwatch permission | quit <pid> | launch [--title s] [--timeout s] [--samples file] -- program [args...]")
}

if command == "permission" {
    emit(["screen_recording": CGPreflightScreenCaptureAccess()])
    exit(0)
}

if command == "quit" {
    guard args.count == 2, let pid = pid_t(args[1]) else { fail("usage: winwatch quit <pid>") }
    guard let app = NSRunningApplication(processIdentifier: pid), app.terminate() else {
        fail("no app with pid \(pid) took the quit event")
    }
    exit(0)
}

guard command == "launch" else { fail("unknown command \(command)") }

var title: String?
var timeout = 60.0
var samplesPath: String?
var rest = Array(args.dropFirst())
while let flag = rest.first, flag != "--" {
    rest.removeFirst()
    guard let value = rest.first else { fail("\(flag) needs a value") }
    rest.removeFirst()
    switch flag {
    case "--title": title = value
    case "--timeout": timeout = Double(value) ?? timeout
    case "--samples": samplesPath = value
    default: fail("unknown flag \(flag)")
    }
}
guard rest.first == "--", rest.count >= 2 else { fail("missing -- <program>") }
rest.removeFirst()

var stopRequested: sig_atomic_t = 0
signal(SIGTERM) { _ in stopRequested = 1 }

let child = Process()
child.executableURL = URL(fileURLWithPath: rest[0])
child.arguments = Array(rest.dropFirst())
child.standardOutput = FileHandle.nullDevice
child.standardError = FileHandle.nullDevice

let start = now()
do { try child.run() } catch { fail("could not start \(rest[0]): \(error)") }
let pid = child.processIdentifier

// The sampler runs on its own thread, so a scan never delays the window check.
let samplerDone = DispatchSemaphore(value: 0)
if let path = samplesPath {
    FileManager.default.createFile(atPath: path, contents: nil)
    guard let out = FileHandle(forWritingAtPath: path) else { fail("can't write \(path)") }
    Thread.detachNewThread {
        var tree = Tree(root: pid)
        var seenAny = false
        while true {
            let stopping = stopRequested != 0
            let t = Double(now() - start) / 1e9
            let scan = tree.scan()
            var load = [0.0]
            getloadavg(&load, 1)
            emit(["t": (t * 1000).rounded() / 1000, "fp": scan.footprint, "rss": scan.resident,
                  "cpu": (tree.totalCPU * 10000).rounded() / 10000, "load": load[0], "pids": scan.pids], to: out)
            if !scan.pids.isEmpty { seenAny = true }
            if stopping || (seenAny && scan.pids.isEmpty) { break }
            usleep(100_000)
        }
        try? out.close()
        samplerDone.signal()
    }
}

var result: [String: Any] = ["pid": Int(pid)]
var windowAt: UInt64?
var titleAt: UInt64?
var pids: Set<pid_t> = [pid]
var lastTreeScan = start
let deadline = start + UInt64(timeout * 1e9)

while now() < deadline && stopRequested == 0 {
    // Most editors own their windows in the launched process. Rescan the tree
    // every 100 ms in case one hands its window to a child.
    if now() - lastTreeScan > 100_000_000 {
        pids = processTree(root: pid)
        lastTreeScan = now()
    }
    let seen = look(pids: pids, title: title)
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

if samplesPath != nil {
    samplerDone.wait()
}
exit(0)
