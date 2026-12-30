import AVFoundation
import CoreLocation
import PhotosUI
import SwiftUI
import UniformTypeIdentifiers
import UserNotifications

/// Montre les notifications même quand l'application est ouverte.
final class Delegate: NSObject, UIApplicationDelegate, UNUserNotificationCenterDelegate {
    func application(_ application: UIApplication, didFinishLaunchingWithOptions options: [UIApplication.LaunchOptionsKey: Any]? = nil) -> Bool {
        UNUserNotificationCenter.current().delegate = self
        return true
    }

    func userNotificationCenter(_ center: UNUserNotificationCenter, willPresent notification: UNNotification) async -> UNNotificationPresentationOptions {
        [.banner, .list, .sound]
    }
}

/// Les fonctions du téléphone et d'Internet.
@MainActor
final class Device: NSObject {
    static let shared = Device()

    // Les statuts que p-rust/src/device.rs et live.rs comprennent.
    private let ok = 200, denied = 403, cancelled = 499, notDeclared = 501, unavailable = 503

    private var photoRequest: Int?
    private var wantsVideo = false
    private var recorder: AVAudioRecorder?
    private var placeRequests: [Int] = []
    private lazy var places: CLLocationManager = {
        let manager = CLLocationManager()
        manager.delegate = self
        return manager
    }()
    private var sockets: [String: (id: Int, task: URLSessionWebSocketTask)] = [:]
    private lazy var live = URLSession(configuration: .default, delegate: self, delegateQueue: .main)

    private func reply(_ id: Int, _ status: Int, _ body: Data = Data()) { Bridge.shared.reply(id, status, body) }

    /// Un panneau qui se ferme emporterait la fenêtre ouverte par-dessus : on attend qu'il soit parti.
    private func waits(_ request: Node, _ tries: Int) -> Bool {
        guard ["take_photo", "pick_photo", "pick_video", "pick_file", "share"].contains(request.text("kind")), tries < 25,
              Bridge.shared.state.node("root")?.has("sheet") != true, Device.root?.presentedViewController != nil
        else { return false }
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.1) { self.handle(request, tries + 1) }
        return true
    }

    func handle(_ request: Node, _ tries: Int = 0) {
        guard let id = request.id("id"), !waits(request, tries) else { return }
        switch request.text("kind") {
        case "http": fetch(id, request)
        case "wait":
            DispatchQueue.main.asyncAfter(deadline: .now() + request.number("delay") / 1000) { self.reply(id, self.ok) }
        // Les appels ne sont pas encore écrits pour iPhone.
        case "allow_microphone": reply(id, 503)
        case "call": DispatchQueue.main.async { self.reply(id, 3) }
        case "connect": connect(id, request)
        case "emit":
            sockets[request.text("name")]?.task.send(.string(request.text("text"))) { _ in }
        case "disconnect":
            sockets.removeValue(forKey: request.text("name"))?.task.cancel(with: .normalClosure, reason: nil)
        case "take_photo": takePhoto(id)
        case "pick_photo": pickPhoto(id)
        case "pick_video": pickPhoto(id, video: true)
        case "pick_file": pickFile(id)
        case "record": record(id)
        case "stop_record":
            guard let recorder else { return reply(id, unavailable) }
            let seconds = max(1, Int(recorder.currentTime.rounded())), name = recorder.url.lastPathComponent
            endRecord()
            reply(id, ok, Device.media(name, "audio/mp4", seconds))
        case "cancel_record":
            let file = recorder?.url
            endRecord()
            if let file { try? FileManager.default.removeItem(at: file) }
        case "subscribe_push", "install": reply(id, unavailable)
        case "delete_photo":
            if let file = Device.photo(request.text("photo")) { try? FileManager.default.removeItem(at: file) }
        case "clear_files":
            if let folder = Device.photo(UUID().uuidString)?.deletingLastPathComponent() {
                for file in (try? FileManager.default.contentsOfDirectory(at: folder, includingPropertiesForKeys: nil)) ?? [] {
                    try? FileManager.default.removeItem(at: file)
                }
            }
        case "notify": notify(id, request)
        case "cancel_notification":
            let name = String(Int(request.number("notification")))
            UNUserNotificationCenter.current().removePendingNotificationRequests(withIdentifiers: [name])
            UNUserNotificationCenter.current().removeDeliveredNotifications(withIdentifiers: [name])
        case "locate": locate(id)
        case "share":
            let sheet = UIActivityViewController(activityItems: [request.text("text")], applicationActivities: nil)
            if let top = Device.top {
                sheet.popoverPresentationController?.sourceView = top.view
                sheet.popoverPresentationController?.sourceRect = CGRect(x: top.view.bounds.midX, y: top.view.bounds.maxY, width: 0, height: 0)
                top.present(sheet, animated: true)
            }
        case "open": open(request.text("url"))
        case "copy": UIPasteboard.general.string = request.text("text")
        case "open_settings": if let url = URL(string: UIApplication.openSettingsURLString) { UIApplication.shared.open(url) }
        case "vibrate": UIImpactFeedbackGenerator(style: .medium).impactOccurred()
        default: break
        }
    }

    static var window: UIWindow? {
        UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }.first?.keyWindow
    }

    private static var root: UIViewController? { window?.rootViewController }

    private static var top: UIViewController? {
        var controller = root
        while let next = controller?.presentedViewController { controller = next }
        return controller
    }

    private func declared(_ permission: String) -> Bool {
        (Bundle.main.object(forInfoDictionaryKey: "PRustPermissions") as? [String] ?? []).contains(permission)
    }

    private func open(_ address: String) {
        var address = address
        switch address.prefix(while: { $0 != ":" }).lowercased() {
        case "http", "https", "tel", "mailto": break
        case "sms": address = address.replacingOccurrences(of: "?body=", with: "&body=")
        case "geo":
            let place = address.dropFirst(4).prefix { $0 != "?" }
            address = "https://maps.apple.com/?q=\(place)"
        default: return
        }
        if let url = URL(string: address) { UIApplication.shared.open(url) }
    }

    // Internet

    private func fetch(_ id: Int, _ w: Node) {
        guard let url = URL(string: w.text("url")), ["http", "https"].contains(url.scheme?.lowercased()) else { return reply(id, 0) }
        var request = URLRequest(url: url, timeoutInterval: 15)
        request.httpMethod = w.text("method")
        for header in w.fields["headers"] as? [[String]] ?? [] where header.count == 2 {
            request.setValue(header[1], forHTTPHeaderField: header[0])
        }
        if let name = w.fields["photo"] as? String {
            // Le fichier n'est pas chargé en entier : seul le morceau demandé est lu.
            guard let file = Device.photo(name), var data = try? Data(contentsOf: file, options: .mappedIfSafe) else { return reply(id, 0) }
            if let part = (w.fields["part"] as? [NSNumber])?.map({ $0.intValue }), part.count == 2 {
                guard part[0] >= 0, part[1] >= 0, part[0] + part[1] <= data.count else { return reply(id, 0) }
                data = data.subdata(in: part[0]..<(part[0] + part[1]))
            }
            request.timeoutInterval = 300
            if let field = w.fields["form"] as? String { request.form(field, w.text("file_name"), data) } else { request.httpBody = data }
        } else if let body = w.fields["body"] as? String {
            request.httpBody = Data(body.utf8)
        }
        Task {
            let answer = try? await URLSession.shared.data(for: request)
            reply(id, (answer?.1 as? HTTPURLResponse)?.statusCode ?? 0, answer?.0 ?? Data())
        }
    }

    private func connect(_ id: Int, _ w: Node) {
        let name = w.text("name")
        sockets.removeValue(forKey: name)?.task.cancel(with: .goingAway, reason: nil)
        guard let url = URL(string: w.text("url")), ["ws", "wss"].contains(url.scheme?.lowercased()) else { return reply(id, 3) }
        let task = live.webSocketTask(with: url)
        sockets[name] = (id, task)
        task.resume()
        listen(name, task)
        ping(name, task)
    }

    private func current(_ name: String, _ task: URLSessionTask) -> Int? {
        sockets[name].flatMap { $0.task === task ? $0.id : nil }
    }

    private func listen(_ name: String, _ task: URLSessionWebSocketTask) {
        Task {
            while let id = current(name, task) {
                do {
                    let message = try await task.receive()
                    guard current(name, task) != nil else { return }
                    if case .string(let text) = message { reply(id, 2, Data(text.utf8)) }
                } catch {
                    return closed(task)
                }
            }
        }
    }

    /// Détecte une connexion coupée sans prévenir, par exemple en changeant de réseau.
    private func ping(_ name: String, _ task: URLSessionWebSocketTask) {
        Task {
            while current(name, task) != nil {
                try? await Task.sleep(for: .seconds(25))
                guard current(name, task) != nil else { return }
                task.sendPing { error in
                    if error != nil { Task { @MainActor in self.closed(task) } }
                }
            }
        }
    }

    fileprivate func opened(_ task: URLSessionTask) {
        if let socket = sockets.values.first(where: { $0.task === task }) { reply(socket.id, 1) }
    }

    fileprivate func closed(_ task: URLSessionTask) {
        guard let (name, socket) = sockets.first(where: { $0.value.task === task }) else { return }
        sockets.removeValue(forKey: name)
        task.cancel()
        reply(socket.id, 3)
    }

    // Photos

    /// Le fichier d'une photo. Le nom vient de Rust : on refuse tout ce qui n'est pas un identifiant.
    nonisolated static func photo(_ name: String) -> URL? {
        let parts = name.split(separator: ".", omittingEmptySubsequences: false)
        guard let id = parts.first, UUID(uuidString: String(id)) != nil, parts.count <= 2,
              parts.count == 1 || parts[1].allSatisfy({ $0.isASCII && ($0.isLetter || $0.isNumber) }),
              let base = try? FileManager.default.url(for: .applicationSupportDirectory, in: .userDomainMask, appropriateFor: nil, create: true)
        else { return nil }
        let folder = base.appendingPathComponent("photos", isDirectory: true)
        try? FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        return folder.appendingPathComponent(parts.count == 1 ? "\(name).jpg" : name)
    }

    /// Une adresse Internet, ou un fichier gardé par l'application.
    nonisolated static func source(_ src: String) -> URL? { src.contains("://") ? URL(string: src) : photo(src) }

    private func takePhoto(_ id: Int) {
        guard UIImagePickerController.isSourceTypeAvailable(.camera) else { return reply(id, unavailable) }
        guard photoRequest == nil else { return reply(id, cancelled) }
        switch AVCaptureDevice.authorizationStatus(for: .video) {
        case .denied, .restricted: return reply(id, denied)
        default: break
        }
        let picker = UIImagePickerController()
        picker.sourceType = .camera
        picker.delegate = self
        present(picker, for: id)
    }

    /// La taille d'un fichier gardé par l'application, en octets.
    nonisolated fileprivate static func size(_ name: String) -> Int {
        photo(name).flatMap { try? $0.resourceValues(forKeys: [.fileSizeKey]).fileSize } ?? 0
    }

    nonisolated private static func media(_ name: String, _ mime: String, _ seconds: Int) -> Data {
        Data("{\"id\":\"\(name)\",\"mime\":\"\(mime)\",\"seconds\":\(seconds),\"size\":\(size(name))}".utf8)
    }

    private func record(_ id: Int) {
        guard declared("micro") else { return reply(id, notDeclared) }
        Task {
            guard await AVAudioApplication.requestRecordPermission() else { return reply(id, denied) }
            let settings: [String: Any] = [
                AVFormatIDKey: kAudioFormatMPEG4AAC, AVSampleRateKey: 44_100, AVNumberOfChannelsKey: 1, AVEncoderBitRateKey: 64_000,
            ]
            try? AVAudioSession.sharedInstance().setCategory(.playAndRecord, options: [.defaultToSpeaker])
            try? AVAudioSession.sharedInstance().setActive(true)
            guard let file = Device.photo(UUID().uuidString.lowercased() + ".m4a"),
                  let new = try? AVAudioRecorder(url: file, settings: settings), new.record()
            else { return reply(id, unavailable) }
            recorder = new
            reply(id, ok, Data("null".utf8))
        }
    }

    private func endRecord() {
        recorder?.stop()
        recorder = nil
        try? AVAudioSession.sharedInstance().setCategory(.playback)
    }

    private func pickPhoto(_ id: Int, video: Bool = false) {
        guard photoRequest == nil else { return reply(id, cancelled) }
        var settings = PHPickerConfiguration()
        settings.filter = video ? .videos : .images
        wantsVideo = video
        let picker = PHPickerViewController(configuration: settings)
        picker.delegate = self
        present(picker, for: id)
    }

    private func pickFile(_ id: Int) {
        guard photoRequest == nil else { return reply(id, cancelled) }
        let picker = UIDocumentPickerViewController(forOpeningContentTypes: [.item], asCopy: true)
        picker.delegate = self
        present(picker, for: id)
    }

    private func present(_ picker: UIViewController, for id: Int) {
        guard let top = Device.top else { return reply(id, unavailable) }
        photoRequest = id
        picker.presentationController?.delegate = self
        top.present(picker, animated: true)
    }

    fileprivate func finish(_ status: Int, _ body: Data = Data()) {
        guard let id = photoRequest else { return }
        photoRequest = nil
        reply(id, status, body)
    }

    /// Garde une copie à l'endroit, réduite, et sans ses informations cachées.
    fileprivate func keep(_ image: UIImage?) {
        guard let image else { return finish(unavailable) }
        Task {
            let name = await Task.detached { () -> String? in
                let pixels = CGSize(width: image.size.width * image.scale, height: image.size.height * image.scale)
                let factor = min(1, 1280 / max(pixels.width, pixels.height))
                let size = CGSize(width: (pixels.width * factor).rounded(), height: (pixels.height * factor).rounded())
                let format = UIGraphicsImageRendererFormat()
                format.scale = 1
                format.opaque = true
                let data = UIGraphicsImageRenderer(size: size, format: format).jpegData(withCompressionQuality: 0.85) { _ in
                    image.draw(in: CGRect(origin: .zero, size: size))
                }
                let name = UUID().uuidString.lowercased()
                guard let file = Device.photo(name), (try? data.write(to: file)) != nil else { return nil }
                return name
            }.value
            if let name { finish(ok, Data("{\"id\":\"\(name)\"}".utf8)) } else { finish(unavailable) }
        }
    }

    // Notifications

    private func notify(_ id: Int, _ w: Node) {
        guard declared("notifications") else { return reply(id, notDeclared) }
        Task {
            let center = UNUserNotificationCenter.current()
            guard (try? await center.requestAuthorization(options: [.alert, .sound])) == true else { return reply(id, denied) }
            let content = UNMutableNotificationContent()
            content.title = w.text("title")
            content.body = w.text("body")
            content.sound = .default
            let delay = w.number("delay")
            let trigger = delay > 0 ? UNTimeIntervalNotificationTrigger(timeInterval: delay, repeats: false) : nil
            let name = String(Int(w.number("notification")))
            do {
                try await center.add(UNNotificationRequest(identifier: name, content: content, trigger: trigger))
                reply(id, ok, Data("null".utf8))
            } catch {
                reply(id, unavailable)
            }
        }
    }

    // Position

    private func locate(_ id: Int) {
        guard declared("position") else { return reply(id, notDeclared) }
        placeRequests.append(id)
        authorize()
    }

    fileprivate func authorize() {
        guard !placeRequests.isEmpty else { return }
        switch places.authorizationStatus {
        case .notDetermined: places.requestWhenInUseAuthorization()
        case .denied, .restricted: located(denied)
        default: places.requestLocation()
        }
    }

    fileprivate func located(_ status: Int, _ body: Data = Data()) {
        let waiting = placeRequests
        placeRequests = []
        for id in waiting { reply(id, status, body) }
    }
}

extension Device: PHPickerViewControllerDelegate, UIImagePickerControllerDelegate, UINavigationControllerDelegate, UIAdaptivePresentationControllerDelegate {
    func picker(_ picker: PHPickerViewController, didFinishPicking results: [PHPickerResult]) {
        picker.dismiss(animated: true)
        guard let source = results.first?.itemProvider else { return finish(499) }
        if wantsVideo {
            source.loadFileRepresentation(forTypeIdentifier: UTType.movie.identifier) { file, _ in
                let quicktime = file?.pathExtension.lowercased() == "mov"
                let name = UUID().uuidString.lowercased() + (quicktime ? ".mov" : ".mp4")
                // Le fichier prêté disparaît après cette fonction : on le copie tout de suite.
                var saved = false
                if let file, let target = Device.photo(name) { saved = (try? FileManager.default.copyItem(at: file, to: target)) != nil }
                let body = saved ? Device.media(name, quicktime ? "video/quicktime" : "video/mp4", 0) : Data()
                let status = saved ? 200 : 503
                Task { @MainActor in self.finish(status, body) }
            }
            return
        }
        source.loadDataRepresentation(forTypeIdentifier: UTType.image.identifier) { data, _ in
            let image = data.flatMap { UIImage(data: $0) }
            Task { @MainActor in self.keep(image) }
        }
    }

    func imagePickerController(_ picker: UIImagePickerController, didFinishPickingMediaWithInfo info: [UIImagePickerController.InfoKey: Any]) {
        picker.dismiss(animated: true)
        keep(info[.originalImage] as? UIImage)
    }

    func imagePickerControllerDidCancel(_ picker: UIImagePickerController) {
        picker.dismiss(animated: true)
        finish(499)
    }

    /// La fenêtre a été tirée vers le bas.
    func presentationControllerDidDismiss(_ controller: UIPresentationController) { finish(499) }
}

extension Device: UIDocumentPickerDelegate {
    func documentPickerWasCancelled(_ controller: UIDocumentPickerViewController) { finish(499) }

    func documentPicker(_ controller: UIDocumentPickerViewController, didPickDocumentsAt urls: [URL]) {
        guard let file = urls.first else { return finish(499) }
        let end = file.pathExtension.lowercased(), simple = (3...4).contains(end.count) && end.allSatisfy { $0.isASCII && ($0.isLetter || $0.isNumber) }
        let name = UUID().uuidString.lowercased() + "." + (simple ? end : "bin")
        guard let target = Device.photo(name), (try? FileManager.default.copyItem(at: file, to: target)) != nil else { return finish(503) }
        let mime = UTType(filenameExtension: end)?.preferredMIMEType ?? "application/octet-stream"
        let values: [String: Any] = ["id": name, "mime": mime, "seconds": 0, "name": file.lastPathComponent, "size": Device.size(name)]
        finish(200, (try? JSONSerialization.data(withJSONObject: values)) ?? Data())
    }
}

private extension URLRequest {
    /// Le fichier part dans un formulaire, comme depuis une page web.
    mutating func form(_ field: String, _ title: String, _ data: Data) {
        let type = value(forHTTPHeaderField: "Content-Type") ?? "image/jpeg"
        let ends = [("image/", "jpg"), ("audio/", "m4a"), ("video/quicktime", "mov"), ("video/webm", "webm"), ("video/", "mp4")]
        let clean = title.map { ["\r", "\n", "\r\n", "\"", "\\"].contains($0) ? " " : $0 }
        let name = clean.isEmpty ? "fichier." + (ends.first { type.hasPrefix($0.0) }?.1 ?? "bin") : String(clean)
        let line = "PRust" + UUID().uuidString.replacingOccurrences(of: "-", with: "")
        var body = Data("--\(line)\r\nContent-Disposition: form-data; name=\"\(field)\"; filename=\"\(name)\"\r\nContent-Type: \(type)\r\n\r\n".utf8)
        body.append(data)
        body.append(Data("\r\n--\(line)--\r\n".utf8))
        setValue("multipart/form-data; boundary=\(line)", forHTTPHeaderField: "Content-Type")
        httpBody = body
    }
}

extension Device: CLLocationManagerDelegate {
    nonisolated func locationManagerDidChangeAuthorization(_ manager: CLLocationManager) {
        Task { @MainActor in self.authorize() }
    }

    nonisolated func locationManager(_ manager: CLLocationManager, didUpdateLocations locations: [CLLocation]) {
        guard let place = locations.last else { return }
        let values = ["latitude": place.coordinate.latitude, "longitude": place.coordinate.longitude, "accuracy": max(0, place.horizontalAccuracy)]
        let body = (try? JSONSerialization.data(withJSONObject: values)) ?? Data()
        Task { @MainActor in self.located(200, body) }
    }

    nonisolated func locationManager(_ manager: CLLocationManager, didFailWithError error: Error) {
        Task { @MainActor in self.located(503) }
    }
}

extension Device: URLSessionWebSocketDelegate {
    nonisolated func urlSession(_ session: URLSession, webSocketTask: URLSessionWebSocketTask, didOpenWithProtocol name: String?) {
        Task { @MainActor in self.opened(webSocketTask) }
    }

    nonisolated func urlSession(_ session: URLSession, webSocketTask: URLSessionWebSocketTask, didCloseWith code: URLSessionWebSocketTask.CloseCode, reason: Data?) {
        Task { @MainActor in self.closed(webSocketTask) }
    }

    nonisolated func urlSession(_ session: URLSession, task: URLSessionTask, didCompleteWithError error: Error?) {
        Task { @MainActor in self.closed(task) }
    }
}
