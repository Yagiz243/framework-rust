import MapKit
import SwiftUI

/// La grande image en haut d'une page, avec la photo ronde qui dépasse dessous.
struct Banner: View {
    let w: Node
    @Environment(\.theme) private var theme

    var body: some View {
        VStack(spacing: 0) {
            LinearGradient(colors: [Color(hex: "#141414"), Color(hex: "#262626")], startPoint: .topLeading, endPoint: .bottomTrailing)
                .overlay { if !w.text("cover").isEmpty { PhotoView(name: w.text("cover")) } }
                .frame(height: 192).clipped()
            Color.clear.frame(height: 52)
        }
        .overlay(alignment: .bottomLeading) {
            Face(photo: w.text("photo"), name: w.text("name"), size: 104).padding(4).background(theme.background, in: Circle()).padding(.leading, 12)
        }
    }
}

/// De petites photos qui se chevauchent, puis une phrase.
struct People: View {
    let w: Node
    @Environment(\.theme) private var theme

    var body: some View {
        let faces = w.nodes(), click = w.id("click")
        Button { Bridge.shared.click(click) } label: {
            HStack(spacing: 7) {
                HStack(spacing: -7) {
                    ForEach(faces.indices, id: \.self) {
                        Face(photo: faces[$0].text("photo"), name: faces[$0].text("name"), size: 21).overlay { Circle().strokeBorder(theme.background, lineWidth: 1.5) }
                    }
                }
                Text(w.text("value")).font(theme.type(12.5, .semibold)).lineLimit(1).opacity(0.74)
            }
            .frame(minHeight: 26)
        }
        .buttonStyle(Press()).disabled(click == nil)
    }
}

// Calendrier

struct MonthBox: View {
    let w: Node
    @Environment(\.theme) private var theme

    var body: some View {
        let days = w.nodes(), offset = Int(w.number("offset")), names = say("MTWTFSS", "LMMJVSD").map(String.init)
        VStack(spacing: 6) {
            HStack {
                turn("M15.41 7.41L14 6l-6 6 6 6 1.41-1.41L10.83 12z", say("Previous month", "Mois précédent"), w.id("previous"))
                Text(w.text("title")).font(theme.style("button")).frame(maxWidth: .infinity)
                turn(nextPath, say("Next month", "Mois suivant"), w.id("next"))
            }
            LazyVGrid(columns: Array(repeating: GridItem(.flexible(), spacing: 5), count: 7), spacing: 6) {
                ForEach(names.indices, id: \.self) { Text(names[$0]).font(theme.type(12, .semibold)).foregroundStyle(theme.soft).id("n\($0)") }
                ForEach(0..<offset, id: \.self) { Color.clear.frame(height: 42).id("v\($0)") }
                ForEach(days.indices, id: \.self) { day(days[$0], $0 + 1).id("j\($0)") }
            }
        }
    }

    private func turn(_ path: String, _ label: String, _ click: Int?) -> some View {
        Button { Bridge.shared.click(click) } label: { Icon(path: path, size: 22).frame(width: 44, height: 44) }
            .buttonStyle(Press()).disabled(click == nil).opacity(click == nil ? 0.35 : 1).accessibilityLabel(label)
    }

    private func day(_ d: Node, _ number: Int) -> some View {
        let look = d.text("look"), click = d.id("click"), shape = RoundedRectangle(cornerRadius: 10)
        let fill: Color = look == "selected" ? theme.fill : look == "free" ? theme.tinted(0.16) : look == "plain" ? .clear : theme.ink.opacity(0.05)
        let ink: Color = look == "selected" ? theme.onFill : look == "free" ? theme.accent : look == "plain" ? theme.ink : theme.ink.opacity(0.38)
        return Button { Bridge.shared.click(click) } label: {
            Text("\(number)").font(theme.type(14, look == "past" || look == "closed" ? .regular : .bold)).strikethrough(look == "closed")
                .foregroundStyle(ink).frame(maxWidth: .infinity).frame(height: 42).background(fill, in: shape)
                .overlay { if look == "plain" { shape.strokeBorder(theme.line) } }
        }
        .buttonStyle(Press()).disabled(click == nil)
    }
}

/// Une courbe simple, avec le début et la fin écrits dessous.
struct Curve: View {
    let w: Node
    @Environment(\.theme) private var theme

    var body: some View {
        let values = w.text("values").split(separator: " ").compactMap { Double($0) }, color = theme.accent
        VStack(spacing: 6) {
            Canvas { context, area in
                guard !values.isEmpty else { return }
                let top = max(1, values.max() ?? 1), step = area.width / CGFloat(max(1, values.count - 1))
                var path = Path()
                path.addLines(values.enumerated().map { CGPoint(x: CGFloat($0.offset) * step, y: area.height - 1 - CGFloat($0.element / top) * (area.height - 8)) })
                var under = path
                under.addLine(to: CGPoint(x: area.width, y: area.height))
                under.addLine(to: CGPoint(x: 0, y: area.height))
                under.closeSubpath()
                context.fill(under, with: .color(color.opacity(0.14)))
                context.stroke(path, with: .color(color), style: StrokeStyle(lineWidth: 2, lineJoin: .round))
            }
            .frame(height: 110).accessibilityHidden(true)
            HStack {
                Text(w.text("from"))
                Spacer()
                Text(w.text("to"))
            }
            .font(theme.type(11)).opacity(0.7)
        }
    }
}

// Carte avec plusieurs points

struct PinMap: View {
    let w: Node
    @Environment(\.theme) private var theme
    @State private var camera: MapCameraPosition = .automatic

    var body: some View {
        let pins = w.nodes("pins")
        MapReader { map in
        Map(position: $camera) {
            ForEach(pins.indices, id: \.self) { i in
                let pin = pins[i], on = pin.flag("selected")
                Annotation("", coordinate: CLLocationCoordinate2D(latitude: pin.number("latitude"), longitude: pin.number("longitude")), anchor: .bottom) {
                    Button { Bridge.shared.click(pin.id("click")) } label: {
                        VStack(spacing: 3) {
                            Text(pin.text("label")).font(theme.type(11, .bold)).lineLimit(1).frame(maxWidth: 130)
                                .foregroundStyle(on ? .white : Color(hex: "#1c1c1c")).fixedSize()
                                .padding(.horizontal, 9).padding(.vertical, 3).background(on ? Color(hex: "#1c1c1c") : .white, in: Capsule())
                            Circle().fill(theme.accent).overlay { Circle().strokeBorder(.white, lineWidth: 4) }.frame(width: on ? 32 : 26, height: on ? 32 : 26)
                        }
                        .shadow(color: .black.opacity(0.25), radius: 3, y: 1)
                    }
                    .buttonStyle(Press()).accessibilityLabel(pin.text("label"))
                }
            }
        }
        .onTapGesture { at in
            guard let pick = w.id("pick"), let place = map.convert(at, from: .local) else { return }
            Bridge.shared.input(pick, "\(place.latitude),\(place.longitude)")
        }
        }
        .frame(height: w.number("height"))
    }
}

// Stories

/// Une story sur tout l'écran. Elle avance seule, et s'arrête tant que le doigt reste posé.
struct StoryView: View {
    let w: Node, paused: Bool
    @Environment(\.theme) private var theme
    @State private var held = false
    @State private var pressed = Date()
    @State private var done = 0.0
    private let tick = Timer.publish(every: 1.0 / 30, on: .main, in: .common).autoconnect()

    private var place: String { "\(w.number("index"))\(w.text("photo"))\(w.text("video"))\(w.text("text"))" }

    var body: some View {
        let photo = w.text("photo"), video = w.text("video"), text = w.text("text"), alone = photo.isEmpty && video.isEmpty
        let top = w.nodes("top"), bottom = w.nodes("bottom"), index = Int(w.number("index"))
        GeometryReader { area in
            ZStack {
                Color(hex: w.text("background"))
                if !video.isEmpty {
                    Film(src: video, playing: !held && !paused, muted: false, fill: false)
                } else if !photo.isEmpty {
                    PhotoView(name: photo)
                }
                if !alone {
                    VStack(spacing: 0) {
                        LinearGradient(colors: [.black.opacity(0.55), .clear], startPoint: .top, endPoint: .bottom).frame(height: 180)
                        Spacer()
                        LinearGradient(colors: [.clear, .black.opacity(0.55)], startPoint: .top, endPoint: .bottom).frame(height: 230)
                    }
                }
            }
            .frame(width: area.size.width, height: area.size.height).clipped().contentShape(Rectangle())
            .gesture(
                DragGesture(minimumDistance: 0, coordinateSpace: .local)
                    .onChanged { _ in
                        if !held {
                            held = true
                            pressed = Date()
                        }
                    }
                    .onEnded { drag in
                        held = false
                        if drag.translation.height > 110 { return Bridge.shared.leave() }
                        guard Date().timeIntervalSince(pressed) < 0.35, abs(drag.translation.width) < 20 else { return }
                        Bridge.shared.click(w.id(drag.location.x < area.size.width * 0.35 ? "previous" : "next"))
                    }
            )
        }
        .ignoresSafeArea()
        .overlay { if alone { Text(text).font(theme.type(26, .bold)).multilineTextAlignment(.center).padding(.horizontal, 30).allowsHitTesting(false) } }
        .overlay(alignment: .top) {
            VStack(spacing: 8) {
                HStack(spacing: 4) {
                    ForEach(0..<max(1, Int(w.number("count"))), id: \.self) { i in
                        GeometryReader { bar in
                            Capsule().fill(.white.opacity(0.35))
                                .overlay(alignment: .leading) { Capsule().fill(.white).frame(width: bar.size.width * (i < index ? 1 : i == index ? min(1, done) : 0)) }
                        }
                        .frame(height: 3)
                    }
                }
                ForEach(top.indices, id: \.self) { NodeView(w: top[$0]) }
            }
            .padding(.horizontal, 12).padding(.vertical, 8)
        }
        .overlay(alignment: .bottom) {
            VStack(alignment: .leading, spacing: 12) {
                if !alone, !text.isEmpty { Text(text).font(theme.type(16, .semibold)).allowsHitTesting(false) }
                ForEach(bottom.indices, id: \.self) { NodeView(w: bottom[$0]) }
            }
            .frame(maxWidth: .infinity, alignment: .leading).padding(.horizontal, 16).padding(.vertical, 14)
        }
        .foregroundStyle(.white).environment(\.cardInk, .white).environment(\.heading, 150).environment(\.inScreen, true)
        .onChange(of: place) { done = 0 }
        .onReceive(tick) { _ in
            guard !held, !paused, done < 1 else { return }
            done += 1 / 30 / max(1, w.number("seconds"))
            if done >= 1 { Bridge.shared.click(w.id("next")) }
        }
    }
}

/// Les mots de P-Rust (« Retour », « Afficher »…) suivent la langue de l'application, ou celle du téléphone.
func say(_ en: String, _ fr: String) -> String { french ? fr : en }
private let french: Bool = {
    let chosen = Bundle.main.infoDictionary?["PRustLanguage"] as? String ?? ""
    return (chosen.isEmpty ? Locale.preferredLanguages.first ?? "" : chosen).hasPrefix("fr")
}()

/// Ce que montre un choix encore vide, quand l'application ne l'a pas dit.
func hint(_ text: String) -> String {
    switch text {
    case "@choose": say("Choose", "Choisir")
    case "@date": say("Choose a date", "Choisir une date")
    case "@time": say("Choose a time", "Choisir une heure")
    default: text
    }
}
