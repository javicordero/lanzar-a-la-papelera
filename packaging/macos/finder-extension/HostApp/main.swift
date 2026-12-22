import Cocoa

final class AppDelegate: NSObject, NSApplicationDelegate {
    private var handledURL = false

    func applicationDidFinishLaunching(_ notification: Notification) {
        // Exit shortly if opened directly (e.g. during registration) without a URL.
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.5) {
            if !self.handledURL {
                NSApp.terminate(nil)
            }
        }
    }

    func application(_ application: NSApplication, open urls: [URL]) {
        handledURL = true
        var paths: [String] = []
        for url in urls {
            guard url.scheme == "throwtotrash",
                  let components = URLComponents(url: url, resolvingAgainstBaseURL: false),
                  let items = components.queryItems else {
                continue
            }
            for item in items where item.name == "path" {
                if let value = item.value, !value.isEmpty, value.hasPrefix("/") {
                    paths.append(value)
                }
            }
        }

        if !paths.isEmpty {
            launchThrowTrash(paths: paths)
        }
        NSApp.terminate(nil)
    }

    private func launchThrowTrash(paths: [String]) {
        let bundled = Bundle.main.resourceURL?.appendingPathComponent("throw-trash")
        let fallback = FileManager.default.homeDirectoryForCurrentUser
            .appendingPathComponent("Library/Application Support/ThrowToTrash/throw-trash")

        let executable: URL?
        if let bundled, FileManager.default.isExecutableFile(atPath: bundled.path) {
            executable = bundled
        } else if FileManager.default.isExecutableFile(atPath: fallback.path) {
            executable = fallback
        } else {
            executable = nil
        }

        guard let binaryURL = executable else {
            return
        }

        let process = Process()
        process.executableURL = binaryURL
        process.arguments = ["--files"] + paths
        process.standardInput = FileHandle.nullDevice
        process.standardOutput = FileHandle.nullDevice
        process.standardError = FileHandle.nullDevice
        try? process.run()
    }
}

let app = NSApplication.shared
let delegate = AppDelegate()
app.setActivationPolicy(.accessory)
app.delegate = delegate
app.run()
