import Cocoa
import FinderSync

@objc(FinderSync)
final class FinderSync: FIFinderSync {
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
        components.queryItems = urls.map { URLQueryItem(name: "path", value: $0.path) }

        guard let actionURL = components.url else {
            return
        }
        NSWorkspace.shared.open(actionURL)
    }
}
