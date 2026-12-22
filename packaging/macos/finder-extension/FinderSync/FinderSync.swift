import Cocoa
import FinderSync

@objc(FinderSync)
final class FinderSync: FIFinderSync {
    private var lastMenuLocation: NSPoint?

    override init() {
        super.init()
        // Monitor the root volume so the top-level menu appears in Desktop,
        // Downloads, Documents, external drives, and other Finder windows.
        FIFinderSyncController.default().directoryURLs = [URL(fileURLWithPath: "/")]
    }

    override func menu(for menuKind: FIMenuKind) -> NSMenu? {
        guard menuKind == .contextualMenuForItems else {
            return nil
        }
        // Capture the right-click point while it is over the selected item,
        // before the user moves the pointer down to click the menu item.
        lastMenuLocation = NSEvent.mouseLocation

        let menu = NSMenu(title: "")
        let item = NSMenuItem(
            title: "Throw to Trash",
            action: #selector(throwToTrash(_:)),
            keyEquivalent: ""
        )
        item.target = self
        if #available(macOS 11.0, *),
           let image = NSImage(systemSymbolName: "trash", accessibilityDescription: "Throw to Trash") {
            item.image = image
        }
        menu.addItem(item)
        return menu
    }

    @objc private func throwToTrash(_ sender: AnyObject?) {
        let controller = FIFinderSyncController.default()
        var urls = controller.selectedItemURLs() ?? []
        if urls.isEmpty, let targeted = controller.targetedURL() {
            urls = [targeted]
        }
        guard !urls.isEmpty else {
            return
        }

        var components = URLComponents()
        components.scheme = "throwtotrash"
        components.host = "throw"
        var queryItems = urls.map { URLQueryItem(name: "path", value: $0.path) }
        if let (ax, ay) = normalizedAnchor(for: lastMenuLocation ?? NSEvent.mouseLocation) {
            queryItems.append(URLQueryItem(name: "ax", value: String(format: "%.4f", ax)))
            queryItems.append(URLQueryItem(name: "ay", value: String(format: "%.4f", ay)))
        }
        components.queryItems = queryItems

        guard let actionURL = components.url else {
            return
        }
        NSWorkspace.shared.open(actionURL)
    }

    private func normalizedAnchor(for point: NSPoint) -> (Double, Double)? {
        let screen = NSScreen.screens.first(where: { $0.frame.contains(point) }) ?? NSScreen.main
        guard let frame = screen?.frame, frame.width > 0, frame.height > 0 else {
            return nil
        }
        let ax = Double((point.x - frame.minX) / frame.width)
        // Cocoa uses bottom-left origin; the overlay expects top-left normalized coords.
        let ay = Double(1.0 - (point.y - frame.minY) / frame.height)
        return (min(max(ax, 0.05), 0.95), min(max(ay, 0.05), 0.95))
    }
}
