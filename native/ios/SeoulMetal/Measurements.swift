import Foundation

/// Adds a line to a file in Documents: megabytes now and at most, and what
/// the engine counts.
enum Measurements {
    static func add(_ text: String, to name: String) {
        guard let folder = FileManager.default.urls(for: .documentDirectory, in: .userDomainMask).first else { return }
        let file = folder.appendingPathComponent(name)
        var info = task_vm_info_data_t()
        var count = mach_msg_type_number_t(MemoryLayout<task_vm_info_data_t>.size / MemoryLayout<natural_t>.size)
        let size = Int(count)
        _ = withUnsafeMutablePointer(to: &info) {
            $0.withMemoryRebound(to: integer_t.self, capacity: size) {
                task_info(mach_task_self_, task_flavor_t(TASK_VM_INFO), $0, &count)
            }
        }
        let old = (try? String(contentsOf: file, encoding: .utf8)) ?? ""
        let line = "\(info.phys_footprint >> 20) \(info.ledger_phys_footprint_peak >> 20) \(text)\n"
        try? (old + line).write(to: file, atomically: true, encoding: .utf8)
    }
}
