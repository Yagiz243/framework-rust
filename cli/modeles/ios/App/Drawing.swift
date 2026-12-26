import SwiftUI

/// Transforme un tracé SVG en tracé SwiftUI. Comprend M L H V C S Q A Z, en majuscules et minuscules.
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
            case "Q":
                let middle = point(), end = point()
                path.addQuadCurve(to: end, control: middle)
                here = end
            case "A":
                let rx = reader.number(), ry = reader.number(), turn = reader.number()
                let large = reader.flag(), sweep = reader.flag()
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

        /// Les deux 0 ou 1 d'un arc peuvent être collés à la suite.
        mutating func flag() -> Bool {
            skip()
            guard at < text.count else { return false }
            at += 1
            return text[at - 1] == "1"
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
    var filled = false

    var body: some View {
        // Un « ~ » devant : l'icône est dessinée au trait.
        let line = path.hasPrefix("~"), shape = Drawing.path(line ? String(path.dropFirst()) : path)
        Canvas { context, area in
            context.scaleBy(x: area.width / 24, y: area.height / 24)
            if !line || filled { context.fill(shape, with: .foreground) }
            if line { context.stroke(shape, with: .foreground, style: StrokeStyle(lineWidth: 2, lineCap: .round, lineJoin: .round)) }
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
    /// Les allures choisies par l'application, avec `look`.
    var pill = false, glass = false, outline = false, compact = false, system = false
    /// Le fond des boutons principaux, et ce qu'on écrit dessus.
    var fill = Color.black, onFill = Color.white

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
        pill = node.flag("pill")
        glass = node.flag("glass")
        outline = node.flag("outline")
        compact = node.flag("compact")
        system = node.flag("system_font")
        fill = node.has("fill") ? Color(hex: node.text("fill")) : accent
        onFill = node.has("on_fill") ? Color(hex: node.text("on_fill")) : onAccent
    }

    var line: Color { ink.opacity(0.14) }
    var soft: Color { ink.opacity(0.68) }
    var error: Color { Color(hex: dark ? "#ffb4ab" : "#b3261e") }
    var onHero: Color { dark ? ink : onAccent }
    /// Coches lues : bleu clair sur une bulle foncée, bleu vif sur une bulle claire.
    var read = Color.blue

    /// Grands aplats : la couleur vive fatigue les yeux en mode sombre.
    var hero: some View { ZStack { dark ? background : accent; dark ? accent.opacity(0.24) : Color.clear } }

    /// L'accent, très clair, posé sur le fond des cartes.
    func tinted(_ part: Double = 0.13) -> Color {
        Color(UIColor(surface).mixed(with: UIColor(accent), part))
    }

    /// La taille et la graisse d'un style. Les titres dépendent de l'endroit : `heading` vaut 150 pour 15 points.
    func measure(_ name: String, _ heading: Int = 0) -> (CGFloat, Font.Weight) {
        if compact, !["display", "brand", "strong"].contains(name) {
            switch name {
            case "title": return (24, .bold)
            case "section": return (19, .bold)
            case "heading": return (heading == 0 ? 19 : CGFloat(heading) / 10, .bold)
            case "button": return (15, .bold)
            case "label": return (15, .semibold)
            case "small", "error": return (14, .semibold)
            case "caption": return (13, .regular)
            default: return (15, .regular)
            }
        }
        switch name {
        case "display": return (150, .heavy)
        case "title": return (28, .heavy)
        case "section": return (20, .bold)
        case "heading": return (18, .bold)
        case "strong": return (19, .heavy)
        case "button": return (16, .bold)
        case "label": return (16, .semibold)
        case "small": return (14, .semibold)
        case "caption": return (14, .regular)
        case "error": return (15, .semibold)
        default: return (16, .regular)
        }
    }

    func style(_ name: String) -> Font {
        let (size, weight) = measure(name)
        return type(size, weight)
    }

    func type(_ size: CGFloat, _ weight: Font.Weight = .regular) -> Font {
        switch font {
        case _ where system && font == "sans": return .system(size: size, weight: weight)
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

extension UIColor {
    func mixed(with other: UIColor, _ part: Double) -> UIColor {
        var r: CGFloat = 0, g: CGFloat = 0, b: CGFloat = 0, x: CGFloat = 0, r2: CGFloat = 0, g2: CGFloat = 0, b2: CGFloat = 0
        getRed(&r, green: &g, blue: &b, alpha: &x)
        other.getRed(&r2, green: &g2, blue: &b2, alpha: &x)
        let part = CGFloat(part)
        return UIColor(red: r + (r2 - r) * part, green: g + (g2 - g) * part, blue: b + (b2 - b) * part, alpha: 1)
    }
}

private struct TightKey: EnvironmentKey { static let defaultValue = false }
private struct PanelKey: EnvironmentKey { static let defaultValue = false }
private struct HeadingKey: EnvironmentKey { static let defaultValue = 0 }
private struct SideKey: EnvironmentKey { static let defaultValue: CGFloat = 0 }
private struct ThemeKey: EnvironmentKey { static let defaultValue = Theme() }
private struct InScreenKey: EnvironmentKey { static let defaultValue = false }
private struct InkKey: EnvironmentKey { static let defaultValue: Color? = nil }

extension EnvironmentValues {
    /// Vrai dans une grille serrée, où les images n'ont pas de coins arrondis.
    var tight: Bool {
        get { self[TightKey.self] }
        set { self[TightKey.self] = newValue }
    }
    /// Vrai dans le panneau qui monte du bas : les lignes n'y ont pas de cadre.
    var inPanel: Bool {
        get { self[PanelKey.self] }
        set { self[PanelKey.self] = newValue }
    }
    /// La taille des titres à cet endroit, ou 0 pour la taille normale.
    var heading: Int {
        get { self[HeadingKey.self] }
        set { self[HeadingKey.self] = newValue }
    }
    /// La marge de la page, que les rangées qui défilent traversent.
    var side: CGFloat {
        get { self[SideKey.self] }
        set { self[SideKey.self] = newValue }
    }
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
