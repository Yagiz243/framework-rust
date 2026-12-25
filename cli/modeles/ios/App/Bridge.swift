import SwiftUI

/// Une description envoyée par Rust.
struct Node {
    let fields: [String: Any]

    func text(_ key: String) -> String { fields[key] as? String ?? "" }
    func flag(_ key: String) -> Bool { fields[key] as? Bool ?? false }
    func number(_ key: String) -> Double { (fields[key] as? NSNumber)?.doubleValue ?? 0 }
    /// L'identifiant d'une action, ou nil si Rust n'en a pas donné.
    func id(_ key: String) -> Int? { (fields[key] as? NSNumber)?.intValue }
    func node(_ key: String) -> Node? { (fields[key] as? [String: Any]).map(Node.init) }
    func nodes(_ key: String = "children") -> [Node] { (fields[key] as? [[String: Any]] ?? []).map(Node.init) }

    var type: String { text("type") }

    /// Vrai pour ce qui garde sa taille dans une ligne.
    var fixed: Bool {
        switch type {
        case "stepper", "tag", "avatar", "icon_button", "time": return true
        case "picture", "photo": return number("size") > 0
        default: return false
        }
    }
}

/// Parle à Rust, toujours depuis le fil principal.
@MainActor
final class Bridge: ObservableObject {
    static let shared = Bridge()
    @Published private(set) var state = Node(fields: [:])
    private var saved = ""

    private init() {
        if let text = UserDefaults.standard.string(forKey: "saved") {
            saved = text
            write(Data(text.utf8))
            ui_load()
        }
        ui_start()
        refresh()
    }

    func click(_ id: Int?) {
        guard let id else { return }
        ui_click(UInt(id))
        refresh()
    }

    func input(_ id: Int?, _ text: String) {
        guard let id else { return }
        write(Data(text.utf8))
        ui_input(UInt(id))
        refresh()
    }

    func reply(_ id: Int, _ status: Int, _ body: Data = Data()) {
        write(body)
        ui_response(UInt32(id), UInt32(status))
        refresh()
    }

    private func write(_ data: Data) {
        let target = ui_input_buffer(UInt(data.count))
        if !data.isEmpty, let target { data.copyBytes(to: target, count: data.count) }
    }

    private func read(_ start: UnsafePointer<UInt8>?, _ count: UInt) -> Data {
        guard let start, count > 0 else { return Data() }
        return Data(bytes: start, count: Int(count))
    }

    private func refresh() {
        let json = try? JSONSerialization.jsonObject(with: read(ui_ptr(), ui_len()))
        state = Node(fields: json as? [String: Any] ?? [:])
        let text = String(decoding: read(ui_saved_ptr(), ui_saved_len()), as: UTF8.self)
        if !text.isEmpty, text != saved {
            saved = text
            UserDefaults.standard.set(text, forKey: "saved")
        }
        ui_take_requests()
        let requests = try? JSONSerialization.jsonObject(with: read(ui_requests_ptr(), ui_requests_len()))
        for request in requests as? [[String: Any]] ?? [] {
            // Au tour suivant : l'écran est à jour, et une réponse immédiate ne s'emmêle pas.
            DispatchQueue.main.async { Device.shared.handle(Node(fields: request)) }
        }
    }
}
