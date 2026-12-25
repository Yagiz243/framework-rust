import SwiftUI

/// Transforme un tracé SVG en tracé SwiftUI. Comprend M L H V C S A Z, en majuscules et minuscules.
enum Drawing {
    @MainActor private static var known: [String: Path] = [:]

    @MainActor static func path(_ text: String) -> Path {
        if let path = known[text] { return path }
        let path = parse(text)
        known[text] = path
        return path
    }

    private static func parse(_ text: String) -> Path {
        var path = Path()
        var reader = Reader(text)
        var here = CGPoint.zero, start = CGPoint.zero, control: CGPoint?
        var command: Character = "M"
        while true {
            if let next = reader.command() { command = next } else if !reader.hasNumber { break }
            let relative = command.isLowercase
            func point() -> CGPoint {
                let x = reader.number(), y = reader.number()
                return relative ? CGPoint(x: here.x + x, y: here.y + y) : CGPoint(x: x, y: y)
            }
            var after: CGPoint?
            switch command.uppercased() {
            case "M":
                here = point()
                start = here
                path.move(to: here)
                command = relative ? "l" : "L"
            case "L":
                here = point()
                path.addLine(to: here)
            case "H":
                let x = reader.number()
                here.x = relative ? here.x + x : x
                path.addLine(to: here)
            case "V":
                let y = reader.number()
                here.y = relative ? here.y + y : y
                path.addLine(to: here)
            case "C":
                let first = point(), second = point(), end = point()
                path.addCurve(to: end, control1: first, control2: second)
                here = end
                after = second
            case "S":
                let first = control.map { CGPoint(x: 2 * here.x - $0.x, y: 2 * here.y - $0.y) } ?? here
                let second = point(), end = point()
                path.addCurve(to: end, control1: first, control2: second)
                here = end
                after = second
            case "A":
                let rx = reader.number(), ry = reader.number(), turn = reader.number()
                let large = reader.number() != 0, sweep = reader.number() != 0
                let end = point()
                arc(&path, from: here, to: end, rx: rx, ry: ry, turn: turn, large: large, sweep: sweep)
                here = end
            default:
                path.closeSubpath()
                here = start
                if !reader.hasCommand { return path }
            }
            control = after
        }
        return path
    }

    /// Un arc SVG, découpé en courbes de Bézier (annexe B.2.4 de la norme SVG).
    private static func arc(
        _ path: inout Path, from a: CGPoint, to b: CGPoint, rx: CGFloat, ry: CGFloat, turn: CGFloat, large: Bool, sweep: Bool
    ) {
        var rx = abs(rx), ry = abs(ry)
        guard rx > 0, ry > 0, a != b else { return path.addLine(to: b) }
        let phi = turn * .pi / 180, c = cos(phi), s = sin(phi)
        let dx = (a.x - b.x) / 2, dy = (a.y - b.y) / 2
        let x = c * dx + s * dy, y = -s * dx + c * dy
        let size = x * x / (rx * rx) + y * y / (ry * ry)
        if size > 1 {
            rx *= sqrt(size)
            ry *= sqrt(size)
        }
        let below = rx * rx * y * y + ry * ry * x * x
        var k = sqrt(max(0, (rx * rx * ry * ry - below) / below))
        if large == sweep { k = -k }
        let cx = k * rx * y / ry, cy = -k * ry * x / rx
        let center = CGPoint(x: c * cx - s * cy + (a.x + b.x) / 2, y: s * cx + c * cy + (a.y + b.y) / 2)
        let first = atan2((y - cy) / ry, (x - cx) / rx)
        var sweepAngle = atan2((-y - cy) / ry, (-x - cx) / rx) - first
        if sweep, sweepAngle < 0 { sweepAngle += 2 * .pi }
        if !sweep, sweepAngle > 0 { sweepAngle -= 2 * .pi }
        let pieces = max(1, Int(ceil(abs(sweepAngle) / (.pi / 2) - 0.001)))
        let step = sweepAngle / CGFloat(pieces), pull = 4 / 3 * tan(step / 4)
        func place(_ u: CGFloat, _ v: CGFloat) -> CGPoint {
            CGPoint(x: center.x + c * rx * u - s * ry * v, y: center.y + s * rx * u + c * ry * v)
        }
        for i in 0..<pieces {
            let t = first + CGFloat(i) * step, n = t + step
            path.addCurve(
                to: i == pieces - 1 ? b : place(cos(n), sin(n)),
                control1: place(cos(t) - pull * sin(t), sin(t) + pull * cos(t)),
                control2: place(cos(n) + pull * sin(n), sin(n) - pull * cos(n))
            )
        }
    }

    private struct Reader {
        private let text: [Character]
        private var at = 0

        init(_ text: String) { self.text = Array(text) }

        private mutating func skip() {
            while at < text.count, text[at] == " " || text[at] == "," || text[at] == "\n" { at += 1 }
        }

        var hasCommand: Bool { mutating get { skip(); return at < text.count && text[at].isLetter } }
        var hasNumber: Bool { mutating get { skip(); return at < text.count && !text[at].isLetter } }

        mutating func command() -> Character? {
            guard hasCommand else { return nil }
            at += 1
            return text[at - 1]
        }

        mutating func number() -> CGFloat {
            skip()
            let start = at
            var dot = false
            if at < text.count, text[at] == "-" || text[at] == "+" { at += 1 }
            while at < text.count, text[at].isNumber || (text[at] == "." && !dot) {
                if text[at] == "." { dot = true }
                at += 1
            }
            if at == start { at += 1 } // caractère inconnu : on avance quand même
            return CGFloat(Double(String(text[start..<min(at, text.count)])) ?? 0)
        }
    }
}

struct Icon: View {
    let path: String
    var size: CGFloat = 23

    var body: some View {
        Canvas { context, area in
            context.scaleBy(x: area.width / 24, y: area.height / 24)
            context.fill(Drawing.path(path), with: .foreground)
        }
        .frame(width: size, height: size)
        .accessibilityHidden(true)
    }
}

struct ArtView: View {
    let art: Node

    var body: some View {
        let width = max(1, art.number("width")), height = max(1, art.number("height"))
        Canvas { context, area in
            context.scaleBy(x: area.width / width, y: area.height / height)
            for shape in art.nodes("shapes") {
                var layer = context
                layer.translateBy(x: shape.number("x"), y: shape.number("y"))
                layer.scaleBy(x: shape.number("scale"), y: shape.number("scale"))
                layer.fill(Drawing.path(shape.text("path")), with: .color(Color(hex: shape.text("color"))))
            }
        }
        .aspectRatio(width / height, contentMode: .fit)
        .accessibilityHidden(true)
    }
}

extension Color {
    init(hex: String) {
        let value = UInt32(hex.dropFirst(), radix: 16) ?? 0
        self.init(
            .sRGB, red: Double(value >> 16 & 255) / 255, green: Double(value >> 8 & 255) / 255, blue: Double(value & 255) / 255
        )
    }
}

/// Couleurs, arrondis et police choisis en Rust.
struct Theme {
    var background = Color.white, surface = Color.white, ink = Color.black, accent = Color.black, onAccent = Color.white
    var radius: CGFloat = 20
    var font = "sans"
    var dark = false

    init() {}

    init(_ node: Node, dark: Bool) {
        let c = node.node(dark ? "dark" : "light") ?? Node(fields: [:])
        background = Color(hex: c.text("background"))
        surface = Color(hex: c.text("surface"))
        ink = Color(hex: c.text("text"))
        accent = Color(hex: c.text("accent"))
        onAccent = Color(hex: c.text("on_accent"))
        let value = UInt32(c.text("on_accent").dropFirst(), radix: 16) ?? 0
        read = Color(hex: (value >> 16 & 255) + (value >> 8 & 255) > 255 ? "#8fdcff" : "#0b45d8")
        radius = node.number("radius")
        font = node.text("font")
        self.dark = dark
    }

    var line: Color { ink.opacity(0.14) }
    var soft: Color { ink.opacity(0.68) }
    var error: Color { Color(hex: dark ? "#ffb4ab" : "#b3261e") }
    var onHero: Color { dark ? ink : onAccent }
    /// Coches lues : bleu clair sur une bulle foncée, bleu vif sur une bulle claire.
    var read = Color.blue

    /// Grands aplats : la couleur vive fatigue les yeux en mode sombre.
    var hero: some View { ZStack { dark ? background : accent; dark ? accent.opacity(0.24) : Color.clear } }

    func type(_ size: CGFloat, _ weight: Font.Weight = .regular) -> Font {
        switch font {
        case "serif": return .system(size: size, weight: weight, design: .serif)
        case "mono": return .system(size: size, weight: weight, design: .monospaced)
        default:
            let name: String
            switch weight {
            case .heavy: name = "ExtraBold"
            case .bold: name = "Bold"
            case .semibold: name = "SemiBold"
            default: name = "Regular"
            }
            return .custom("Figtree-\(name)", size: size)
        }
    }
}

private struct ThemeKey: EnvironmentKey { static let defaultValue = Theme() }
private struct InScreenKey: EnvironmentKey { static let defaultValue = false }
private struct InkKey: EnvironmentKey { static let defaultValue: Color? = nil }

extension EnvironmentValues {
    var theme: Theme {
        get { self[ThemeKey.self] }
        set { self[ThemeKey.self] = newValue }
    }
    /// Couleur du texte dans une carte mise en avant, ou nil ailleurs.
    var cardInk: Color? {
        get { self[InkKey.self] }
        set { self[InkKey.self] = newValue }
    }
    /// Dans un écran, les colonnes s'alignent à gauche ; sinon elles sont centrées.
    var inScreen: Bool {
        get { self[InScreenKey.self] }
        set { self[InScreenKey.self] = newValue }
    }
}

/// L'heure si c'est aujourd'hui, la date sinon.
func clock(_ at: Double) -> String {
    let date = Date(timeIntervalSince1970: at)
    return Calendar.current.isDateInToday(date)
        ? date.formatted(date: .omitted, time: .shortened)
        : date.formatted(.dateTime.day().month(.abbreviated))
}
