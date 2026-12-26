import AppKit

func usage(_ pid: pid_t) -> rusage_info_v2 {
    var info = rusage_info_v2()
    let status = withUnsafeMutablePointer(to: &info) {
        $0.withMemoryRebound(to: rusage_info_t?.self, capacity: 1) {
            proc_pid_rusage(pid, RUSAGE_INFO_V2, $0)
        }
    }
    guard status == 0 else {
        perror("proc_pid_rusage")
        exit(1)
    }
    return info
}

let pid = pid_t(CommandLine.arguments[1])!
let seconds = Int(CommandLine.arguments[2])!
guard let app = NSRunningApplication(processIdentifier: pid) else {
    fputs("The test process is not a running application\n", stderr)
    exit(1)
}

// Keep the test window visible but inactive. Hiding it changes the resident graphics buffers.
let helper = NSApplication.shared
helper.setActivationPolicy(.accessory)
helper.activate(ignoringOtherApps: true)

func waitInBackground() {
    RunLoop.current.run(until: Date(timeIntervalSinceNow: 1))
    guard !app.isHidden, !app.isActive, NSWorkspace.shared.frontmostApplication != app else {
        fputs("The test application must remain visible in the background\n", stderr)
        exit(1)
    }
}

waitInBackground()
waitInBackground()
let start = mach_absolute_time()
let first = usage(pid)
var rss = [UInt64]()
var footprint = [UInt64]()
var last = first
for _ in 0..<seconds {
    waitInBackground()
    last = usage(pid)
    rss.append(last.ri_resident_size)
    footprint.append(last.ri_phys_footprint)
}
// Both the process CPU counters and elapsed time are in Mach ticks.
let elapsed = Double(mach_absolute_time() - start)
let cpu = (last.ri_user_time - first.ri_user_time) + (last.ri_system_time - first.ri_system_time)
var timebase = mach_timebase_info_data_t()
mach_timebase_info(&timebase)
let duration = elapsed * Double(timebase.numer) / Double(timebase.denom) / 1e9
let result: [String: Any] = [
    "rss": rss,
    "footprint": footprint,
    "cpu_percent": 100 * Double(cpu) / elapsed,
    "wakeups_per_second": Double(last.ri_interrupt_wkups - first.ri_interrupt_wkups) / duration,
]
print(String(decoding: try JSONSerialization.data(withJSONObject: result), as: UTF8.self))
