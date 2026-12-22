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
        var ax: String?
        var ay: String?
        for url in urls {
            guard url.scheme == "throwtotrash",
                  let components = URLComponents(url: url, resolvingAgainstBaseURL: false),
                  let items = components.queryItems else {
                continue
            }
            for item in items {
                guard let value = item.value, !value.isEmpty else {
                    continue
                }
                switch item.name {
                case "path" where value.hasPrefix("/"):
                    paths.append(value)
                case "ax":
                    ax = value
                case "ay":
                    ay = value
                default:
                    break
                }
            }
        }

        if !paths.isEmpty {
            launchThrowTrash(paths: paths, ax: ax, ay: ay)
        }
        NSApp.terminate(nil)
    }

    private func launchThrowTrash(paths: [String], ax: String?, ay: String?) {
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

        var args: [String] = []
        if let ax, let ay,
           let x = Double(ax), let y = Double(ay),
           x.isFinite, y.isFinite {
            args.append(contentsOf: ["--anchor", ax, ay])
        }
        args.append("--files")
        args.append(contentsOf: paths)

        let process = Process()
        process.executableURL = binaryURL
        process.arguments = args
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
