import AVFoundation
import SwiftUI

let heartPath = "~M2 9.5a5.5 5.5 0 0 1 9.591-3.676.56.56 0 0 0 .818 0A5.49 5.49 0 0 1 22 9.5c0 2.29-1.5 4-3 5.5l-5.492 5.313a2 2 0 0 1-3 .019L5 15c-1.5-1.5-3-3.2-3-5.5"
/// Le même badge, au trait : plusieurs côte à côte restent lisibles.
let badgeLine = "~M3.85 8.62a4 4 0 0 1 4.78-4.77 4 4 0 0 1 6.74 0 4 4 0 0 1 4.78 4.78 4 4 0 0 1 0 6.74 4 4 0 0 1-4.77 4.78 4 4 0 0 1-6.75 0 4 4 0 0 1-4.78-4.77 4 4 0 0 1 0-6.76M9 12l2 2 4-4"
let badgePath = "M23 12l-2.44-2.79.34-3.69-3.61-.82-1.89-3.2L12 2.96 8.6 1.5 6.71 4.69 3.1 5.5l.34 3.7L1 12l2.44 2.79-.34 3.7 3.61.82L8.6 22.5l3.4-1.47 3.4 1.46 1.89-3.19 3.61-.82-.34-3.69L23 12zm-12.91 4.72l-3.8-3.81 1.48-1.48 2.32 2.33 5.85-5.87 1.48 1.48-7.33 7.35z"
private let findPath = "~M21 21l-4.34-4.34M11 3a8 8 0 1 0 0 16a8 8 0 0 0 0-16"

/// Un petit nombre, comme sur les messages non lus.
struct Dot: View {
    let text: String
    @Environment(\.theme) private var theme

    var body: some View {
        Text(text).font(theme.type(11, .bold)).foregroundStyle(theme.onFill)
            .padding(.horizontal, 5).frame(minWidth: 18, minHeight: 18)
            .background(theme.fill, in: Capsule()).fixedSize()
    }
}

struct IconButtonBox: View {
    let w: Node
    @Environment(\.theme) private var theme
    @Environment(\.cardInk) private var cardInk
    @State private var pop: CGFloat = 1

    var body: some View {
        let click = w.id("click"), primary = w.flag("primary"), plain = w.flag("plain"), active = w.flag("active"), small = w.flag("small")
        let side: CGFloat = small ? 36 : theme.compact ? 44 : 48
        let ink: Color = w.has("tint") ? Color(hex: w.text("tint")) : active || w.flag("accent") ? theme.accent : primary ? theme.onFill : cardInk ?? theme.ink
        let fill: Color = plain ? .clear : primary ? theme.fill : theme.pill ? theme.surface : theme.ink.opacity(0.07)
        Button { Bridge.shared.click(click) } label: {
            HStack(spacing: 6) {
                Icon(path: w.text("icon"), size: small ? 17 : 23, filled: active).scaleEffect(pop)
                if w.has("count") { Text(w.text("count")).font(theme.type(small ? 12.5 : 14, .semibold)) }
            }
            .foregroundStyle(ink)
            .padding(.horizontal, w.has("count") ? 6 : 0)
            .frame(minWidth: side, minHeight: side)
            .background(fill, in: Capsule())
            .overlay { if theme.pill, !plain, !primary { Capsule().strokeBorder(theme.line) } }
            .overlay(alignment: .topTrailing) { if !w.text("dot").isEmpty { Dot(text: w.text("dot")).offset(x: 3, y: -2) } }
        }
        .buttonStyle(Press()).disabled(click == nil).opacity(click == nil && !plain ? 0.45 : 1).fixedSize()
        .accessibilityLabel(w.text("label"))
        .onChange(of: active) { _, on in
            // Le cœur rebondit quand on l'allume.
            guard on else { return }
            pop = 0.6
            withAnimation(.spring(response: 0.3, dampingFraction: 0.4)) { pop = 1 }
        }
    }
}

/// Bouton court, sans fond, ou foncé.
struct SmallButton: View {
    let w: Node
    @Environment(\.theme) private var theme
    @Environment(\.cardInk) private var cardInk

    var body: some View {
        let click = w.id("click"), plain = w.flag("plain"), small = w.flag("small"), primary = w.flag("primary"), solid = w.flag("solid")
        let own: Color? = w.has("tint") ? Color(hex: w.text("tint")) : w.flag("accent") ? theme.accent : nil
        let ink: Color = plain ? own ?? cardInk ?? theme.ink : primary ? theme.onFill : solid ? .white : own ?? theme.ink
        let fill: Color = plain ? .clear : primary ? theme.fill : solid ? (theme.dark ? Color(hex: "#2a2a2a") : theme.ink) : theme.surface
        let shape = RoundedRectangle(cornerRadius: theme.pill ? 100 : theme.radius * 0.8)
        Button { Bridge.shared.click(click) } label: {
            HStack(spacing: 7) {
                if !w.text("icon").isEmpty { Icon(path: w.text("icon"), size: 17) }
                Text(w.text("label")).font(theme.style("small")).lineLimit(1)
            }
            .foregroundStyle(ink)
            .padding(.horizontal, plain ? 6 : 16)
            .frame(maxWidth: small ? nil : .infinity, minHeight: small ? 38 : 48)
            .background(fill, in: shape)
            .overlay { if !plain, !primary, !solid { shape.strokeBorder(theme.line) } }
        }
        // Sans fond, le texte s'aligne avec ce qui l'entoure.
        .buttonStyle(Press()).disabled(click == nil).padding(.leading, plain && small ? -6 : 0)
        .fixedSize(horizontal: small, vertical: false)
    }
}

struct Chips: View {
    let w: Node
    var side: CGFloat = 0
    var night = false
    @Environment(\.theme) private var theme

    var body: some View {
        let all = w.nodes(), lines = w.flag("lines"), chosen = all.firstIndex { $0.flag("selected") }
        ScrollViewReader { reader in
            ScrollView(.horizontal, showsIndicators: false) {
                HStack(spacing: lines ? 22 : 8) {
                    ForEach(all.indices, id: \.self) { i in
                        Button { Bridge.shared.click(all[i].id("click")) } label: {
                            if lines { line(all[i]) } else { pill(all[i]) }
                        }
                        .buttonStyle(Press()).accessibilityAddTraits(all[i].flag("selected") ? .isSelected : []).id(i)
                    }
                }
                .padding(.horizontal, side)
            }
            .background(alignment: .bottom) { if lines { (night ? Color(hex: "#262626") : theme.line).frame(height: 1) } }
            // L'onglet choisi reste visible.
            .onChange(of: chosen, initial: true) { _, now in if lines, let now { withAnimation { reader.scrollTo(now, anchor: .center) } } }
        }
    }

    private func line(_ c: Node) -> some View {
        let selected = c.flag("selected"), ink = night ? Color.white : theme.ink
        return Text(c.text("label")).font(theme.type(14.5, .semibold)).lineLimit(1).padding(.vertical, 13)
            .foregroundStyle(ink.opacity(selected ? 1 : 0.66))
            .overlay(alignment: .bottom) { if selected { theme.accent.frame(height: 2.5) } }
    }

    private func pill(_ c: Node) -> some View {
        let selected = c.flag("selected"), soft = theme.outline && !night
        let fill: Color = night && !selected ? Color(hex: "#1c1c1c") : selected && soft ? theme.accent.opacity(0.14) : selected ? theme.fill : theme.surface
        let ink: Color = night && !selected ? .white : selected && !soft ? theme.onFill : theme.ink
        let border: Color = night ? (selected ? theme.accent : Color(hex: "#3a3a3a")) : selected ? (soft ? theme.accent : .clear) : theme.line
        return HStack(spacing: 7) {
            if !c.text("icon").isEmpty { Icon(path: c.text("icon"), size: 16).opacity(0.7) }
            Text(c.text("label")).font(theme.type(theme.compact ? 13 : 15, .semibold)).lineLimit(1)
        }
        .foregroundStyle(ink).padding(.horizontal, theme.compact ? 14 : 18).frame(height: theme.compact ? 40 : 44)
        .background(fill, in: Capsule()).overlay { Capsule().strokeBorder(border) }
    }
}

struct SearchBar: View {
    let w: Node
    @Environment(\.theme) private var theme

    var body: some View {
        Button { Bridge.shared.click(w.id("click")) } label: {
            HStack(spacing: 12) {
                Icon(path: findPath, size: 18)
                VStack(alignment: .leading, spacing: 0) {
                    Text(w.text("label")).font(theme.type(14, .bold)).lineLimit(1)
                    if !w.text("detail").isEmpty { Text(w.text("detail")).font(theme.type(12)).foregroundStyle(theme.soft).lineLimit(1) }
                }
                .frame(maxWidth: .infinity, alignment: .leading)
                Icon(path: findPath, size: 18).foregroundStyle(theme.onFill).frame(width: 42, height: 42).background(theme.fill, in: Circle())
            }
            .foregroundStyle(theme.ink).padding(.leading, 18).padding(.trailing, 8).frame(height: 58)
            .background(theme.surface, in: Capsule()).overlay { Capsule().strokeBorder(theme.line) }
        }
        .buttonStyle(Press()).accessibilityLabel(w.text("label"))
    }
}

/// Les badges de couleur après un nom.
struct Badges: View {
    let colors: String, size: CGFloat

    var body: some View {
        let list = colors.split(separator: ",").map(String.init)
        HStack(spacing: 0) {
            ForEach(list.indices, id: \.self) { Icon(path: badgeLine, size: size).foregroundStyle(Color(hex: list[$0])) }
        }
        .accessibilityElement().accessibilityLabel(say("Verified", "Certifié"))
    }
}

/// Un texte, avec tout ce qui peut l'accompagner.
struct Words: View {
    let w: Node
    var section = false
    @Environment(\.theme) private var theme
    @Environment(\.cardInk) private var cardInk
    @Environment(\.inScreen) private var inScreen
    @Environment(\.heading) private var heading

    var body: some View {
        let name = w.text("style"), center = w.flag("center") || !inScreen, fit = w.flag("fit")
        let (base, weight) = theme.measure(section ? "section" : name, heading)
        let eyebrow = w.flag("eyebrow"), size: CGFloat = eyebrow ? 11.5 : w.flag("small") ? 12 : base
        let ink: Color = w.has("tint") ? Color(hex: w.text("tint")) : w.flag("accent") ? theme.accent : name == "error" ? theme.error : cardInk ?? theme.ink
        let lines: Int? = w.flag("one_line") || name == "display" ? 1 : w.has("max_lines") ? Int(w.number("max_lines")) : nil
        let value = eyebrow ? w.text("value").uppercased() : w.text("value"), mark = w.text("icon"), badges = w.text("badges")
        let line = HStack(spacing: badges.isEmpty ? 6 : 5) {
            if !mark.isEmpty { Icon(path: mark, size: value.isEmpty ? 19 : 16) }
            if !value.isEmpty {
                Text(value).font(theme.type(size, eyebrow ? .semibold : weight)).tracking(eyebrow ? 1 : 0)
                    .minimumScaleFactor(name == "display" ? 0.4 : 1).lineLimit(lines)
                    .multilineTextAlignment(center ? .center : .leading)
                    .fixedSize(horizontal: false, vertical: name != "display")
            }
            if !badges.isEmpty { Badges(colors: badges, size: min(size * 1.05, 18)) }
            if w.flag("verified") { Icon(path: badgePath, size: 16).foregroundStyle(theme.accent).accessibilityLabel(say("Verified", "Vérifié")) }
        }
        .foregroundStyle(ink).opacity(name == "caption" && !w.has("tint") && !w.flag("accent") ? 0.74 : 1)
        .frame(maxWidth: !fit && (w.flag("center") || inScreen) ? .infinity : nil, alignment: center ? .center : .leading)
        .accessibilityElement(children: .combine)
        .accessibilityAddTraits(name == "heading" || name == "title" ? .isHeader : [])
        if let click = w.id("click") {
            line.contentShape(Rectangle()).onTapGesture { Bridge.shared.click(click) }.accessibilityAddTraits(.isButton)
        } else {
            line
        }
    }
}

// Images

/// Une photo ronde, ou la première lettre du nom quand elle manque.
struct Face: View {
    let photo: String, name: String, size: CGFloat
    @Environment(\.theme) private var theme

    var body: some View {
        theme.tinted().overlay { if photo.isEmpty { Letter(name: name, size: size) } else { PhotoView(name: photo) } }
            .frame(width: size, height: size).clipShape(Circle())
    }
}

struct Letter: View {
    let name: String, size: CGFloat
    @Environment(\.theme) private var theme

    var body: some View {
        Text(name.trimmingCharacters(in: .whitespaces).prefix(1).uppercased())
            .font(theme.type(min(40, max(9, size * 0.4)), .bold)).foregroundStyle(theme.accent)
    }
}

/// Deux touches : un grand cœur apparaît, puis s'en va.
struct Burst: View {
    let count: Int

    var body: some View { if count > 0 { Heart().id(count) } }

    private struct Heart: View {
        @State private var big = false
        @State private var gone = false

        var body: some View {
            Icon(path: String(heartPath.dropFirst()), size: 96).foregroundStyle(.white).shadow(color: .black.opacity(0.4), radius: 8)
                .scaleEffect(big ? 1 : 0.3).opacity(gone ? 0 : big ? 1 : 0).allowsHitTesting(false)
                .onAppear {
                    withAnimation(.spring(response: 0.28, dampingFraction: 0.55)) { big = true }
                    withAnimation(.easeIn(duration: 0.2).delay(0.55)) { gone = true }
                }
        }
    }
}

/// Les touches sur une image ou une vidéo.
struct Touches: ViewModifier {
    let once: (() -> Void)?, twice: (() -> Void)?

    func body(content: Content) -> some View {
        if let twice {
            content.onTapGesture(count: 2, perform: twice).onTapGesture { once?() }
        } else if let once {
            content.onTapGesture(perform: once)
        } else {
            content
        }
    }
}

struct PhotoBox: View {
    let w: Node
    var radius: CGFloat
    @Environment(\.theme) private var theme
    @Environment(\.tight) private var tight
    @State private var bursts = 0

    var body: some View {
        let size = w.number("size"), round = w.flag("round")
        let shape = AnyShape(round ? AnyShape(Circle()) : AnyShape(RoundedRectangle(cornerRadius: radius)))
        frame(size) { inside(size).clipShape(shape) }
            .contentShape(shape)
            .modifier(Touches(
                once: w.id("click").map { id in { Bridge.shared.click(id) } },
                twice: w.id("double").map { id in { bursts += 1; Bridge.shared.click(id) } }
            ))
            .overlay { if w.flag("ring") { Circle().strokeBorder(theme.accent, lineWidth: 2.5).padding(-5).allowsHitTesting(false) } }
            .overlay(alignment: .topTrailing) { if w.has("heart") { heart } }
            .overlay(alignment: .bottomTrailing) {
                if w.flag("plus") {
                    Icon(path: "~M5 12h14M12 5v14", size: 12).foregroundStyle(theme.onFill).frame(width: 17, height: 17)
                        .background(theme.fill, in: Circle()).padding(2).background(theme.background, in: Circle()).offset(x: 3, y: 3).allowsHitTesting(false)
                }
            }
            .accessibilityElement(children: w.has("heart") ? .contain : .ignore)
            .accessibilityLabel(w.has("fallback") ? w.text("fallback") : w.has("over") ? w.text("over") : "Photo")
            .accessibilityAddTraits(w.id("click") == nil ? .isImage : [.isImage, .isButton])
            .accessibilityAction { Bridge.shared.click(w.id("click")) }
    }

    @ViewBuilder private func frame(_ size: Double, @ViewBuilder _ content: () -> some View) -> some View {
        if size > 0 {
            content().frame(width: size, height: size)
        } else if w.has("ratio") {
            Color.clear.aspectRatio(w.number("ratio"), contentMode: .fit).overlay { content() }
        } else {
            content().frame(maxWidth: .infinity).frame(height: w.number("height"))
        }
    }

    private func inside(_ size: Double) -> some View {
        let empty = w.text("photo").isEmpty, over = w.text("over")
        let back: Color = w.flag("whole") ? .clear : empty && w.has("fallback") ? theme.tinted() : theme.ink.opacity(0.07)
        return back
            .overlay {
                if empty { Letter(name: w.text("fallback"), size: size > 0 ? size : 90) } else { PhotoView(name: w.text("photo"), whole: w.flag("whole")) }
            }
            .overlay(alignment: .bottom) {
                if !over.isEmpty {
                    VStack(alignment: .leading, spacing: 1) {
                        Text(over).font(theme.type(14, .bold)).lineLimit(1)
                        if !w.text("over_detail").isEmpty { Text(w.text("over_detail")).font(theme.type(12)) }
                    }
                    .foregroundStyle(.white).frame(maxWidth: .infinity, alignment: .leading)
                    .padding(EdgeInsets(top: 34, leading: 12, bottom: 12, trailing: 12))
                    .background(LinearGradient(colors: [.clear, .black.opacity(0.72)], startPoint: .top, endPoint: .bottom))
                }
            }
            .overlay(alignment: .topLeading) {
                if !w.text("badge").isEmpty {
                    HStack(spacing: 4) {
                        if w.has("tint") { Icon(path: badgePath, size: 12).foregroundStyle(Color(hex: w.text("tint"))) }
                        Text(w.text("badge")).font(theme.type(11, .bold)).foregroundStyle(Color(hex: "#1c1c1c")).lineLimit(1)
                    }
                    .padding(.horizontal, 9).padding(.vertical, 3).background(.white, in: Capsule()).padding(tight ? 6 : 10)
                }
            }
            .overlay { Burst(count: bursts) }
    }

    private var heart: some View {
        let loved = w.flag("loved")
        return Button { Bridge.shared.click(w.id("heart")) } label: {
            ZStack {
                Icon(path: heartPath, size: 23, filled: true).foregroundStyle(.black.opacity(0.28))
                Icon(path: heartPath, size: 22, filled: loved).foregroundStyle(loved ? theme.accent : .white)
            }
            .frame(width: 46, height: 46)
        }
        .buttonStyle(Press()).accessibilityLabel(say("Favourite", "Favori")).accessibilityAddTraits(loved ? .isSelected : [])
    }
}

/// Une rangée qu'on fait glisser.
struct Strip: View {
    let w: Node
    var side: CGFloat = 0
    @Environment(\.theme) private var theme
    @State private var page: Int?

    var body: some View {
        let children = w.nodes()
        if w.flag("paged") {
            ScrollView(.horizontal, showsIndicators: false) {
                HStack(spacing: 0) {
                    ForEach(children.indices, id: \.self) { NodeView(w: children[$0]).containerRelativeFrame(.horizontal) }
                }
                .scrollTargetLayout()
            }
            .scrollTargetBehavior(.paging).scrollPosition(id: $page).scrollDisabled(children.count < 2)
            .overlay(alignment: .topLeading) {
                if children.count > 1 {
                    Text("\((page ?? 0) + 1)/\(children.count)").font(theme.type(12, .semibold)).foregroundStyle(.white)
                        .padding(.horizontal, 10).padding(.vertical, 3).background(.black.opacity(0.55), in: Capsule()).padding(12)
                }
            }
        } else {
            ScrollView(.horizontal, showsIndicators: false) {
                HStack(alignment: .top, spacing: 10) {
                    ForEach(children.indices, id: \.self) { NodeView(w: children[$0], gap: 6).frame(width: w.number("width")) }
                }
                // La place de l'anneau autour des photos rondes.
                .padding(.horizontal, side).padding(.vertical, 6)
            }
        }
    }
}

/// Une rangée qui passe à la ligne.
struct Flow: Layout {
    var space: CGFloat = 8

    private func rows(_ width: CGFloat, _ views: Subviews) -> [(items: [(Int, CGSize)], height: CGFloat)] {
        var rows: [(items: [(Int, CGSize)], height: CGFloat)] = []
        var used = CGFloat.infinity
        for i in views.indices {
            var size = views[i].sizeThatFits(.unspecified)
            if size.width > width { size = views[i].sizeThatFits(ProposedViewSize(width: width, height: nil)) }
            if used + space + size.width > width {
                rows.append(([], 0))
                used = -space
            }
            rows[rows.count - 1].items.append((i, size))
            rows[rows.count - 1].height = max(rows[rows.count - 1].height, size.height)
            used += space + size.width
        }
        return rows
    }

    func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) -> CGSize {
        let width = proposal.width ?? 350, rows = rows(width, subviews)
        return CGSize(width: width, height: rows.map(\.height).reduce(0, +) + space * CGFloat(max(0, rows.count - 1)))
    }

    func placeSubviews(in bounds: CGRect, proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) {
        var y = bounds.minY
        for row in rows(bounds.width, subviews) {
            var x = bounds.minX
            for (i, size) in row.items {
                subviews[i].place(at: CGPoint(x: x, y: y + (row.height - size.height) / 2), proposal: ProposedViewSize(size))
                x += size.width + space
            }
            y += row.height + space
        }
    }
}

// Vidéos qui se lancent toutes seules

final class FilmBox: UIView {
    override static var layerClass: AnyClass { AVPlayerLayer.self }
    private var player: AVPlayer?
    private var src = ""
    private var wanted = false
    private var fills = false
    private var watch: NSKeyValueObservation?
    private var notes: [NSObjectProtocol] = []
    private let wait = UIActivityIndicatorView(style: .medium)
    private var film: AVPlayerLayer { layer as! AVPlayerLayer }

    override init(frame: CGRect) {
        super.init(frame: frame)
        backgroundColor = .black
        wait.color = .white
        wait.startAnimating()
        addSubview(wait)
        watch = film.observe(\.isReadyForDisplay) { [weak self] film, _ in
            let ready = film.isReadyForDisplay
            DispatchQueue.main.async {
                self?.wait.isHidden = ready
                self?.fit()
            }
        }
        notes.append(NotificationCenter.default.addObserver(forName: UIApplication.didBecomeActiveNotification, object: nil, queue: .main) { [weak self] _ in
            MainActor.assumeIsolated { self?.apply() }
        })
    }

    required init?(coder: NSCoder) { nil }

    override func layoutSubviews() {
        super.layoutSubviews()
        wait.center = CGPoint(x: bounds.midX, y: bounds.midY)
    }

    func show(_ new: String, playing: Bool, muted: Bool, fill: Bool) {
        fills = fill
        if new != src {
            src = new
            close()
            guard let url = Device.source(new) else { return }
            let item = AVPlayerItem(url: url), next = AVPlayer(playerItem: item)
            player = next
            film.player = next
            // La vidéo recommence toute seule.
            notes.append(NotificationCenter.default.addObserver(forName: AVPlayerItem.didPlayToEndTimeNotification, object: item, queue: .main) { [weak next] _ in
                MainActor.assumeIsolated {
                    next?.seek(to: .zero)
                    next?.play()
                }
            })
        }
        fit()
        wanted = playing
        player?.isMuted = muted
        // Sans le son, la musique de la personne continue ; avec le son, on l'entend même en silencieux.
        let audio = AVAudioSession.sharedInstance()
        if playing, audio.category != .playAndRecord {
            let need: AVAudioSession.Category = muted && !Sound.shared.playing ? .ambient : .playback
            if audio.category != need { try? audio.setCategory(need) }
        }
        apply()
    }

    /// Filmée debout, elle remplit aussi le cadre, sans bande noire ; couchée, on la montre entière.
    private func fit() {
        let size = player?.currentItem?.presentationSize ?? .zero
        film.videoGravity = fills || size.width > 0 && size.height >= size.width * 1.5 ? .resizeAspectFill : .resizeAspect
    }

    private func apply() { if wanted { player?.play() } else { player?.pause() } }

    func close() {
        player?.pause()
        player = nil
        film.player = nil
        wait.isHidden = false
        while notes.count > 1 { NotificationCenter.default.removeObserver(notes.removeLast()) }
    }

    func end() {
        close()
        notes.forEach(NotificationCenter.default.removeObserver)
        notes = []
    }
}

struct Film: UIViewRepresentable {
    let src: String, playing: Bool, muted: Bool, fill: Bool

    func makeUIView(context: Context) -> FilmBox { FilmBox() }
    func updateUIView(_ view: FilmBox, context: Context) { view.show(src, playing: playing, muted: muted, fill: fill) }
    static func dismantleUIView(_ view: FilmBox, coordinator: ()) { view.end() }
}

/// Prévient quand un composant est assez visible à l'écran.
struct Seen: ViewModifier {
    let part: CGFloat
    let change: (Bool) -> Void

    func body(content: Content) -> some View {
        content.background {
            GeometryReader { area in
                Color.clear.onChange(of: visible(area.frame(in: .global)), initial: true) { _, now in change(now) }
            }
        }
    }

    private func visible(_ box: CGRect) -> Bool {
        let shown = box.intersection(UIScreen.main.bounds)
        return !shown.isNull && box.height > 0 && shown.height >= box.height * part && shown.width >= box.width * 0.5
    }
}

struct SoundButton: View {
    @Binding var muted: Bool
    var size: CGFloat = 34

    var body: some View {
        Button { muted.toggle() } label: {
            Image(systemName: muted ? "speaker.slash.fill" : "speaker.wave.2.fill").font(.system(size: size * 0.42)).foregroundStyle(.white)
                .frame(width: size, height: size).background(.black.opacity(0.48), in: Circle()).frame(width: 46, height: 46)
        }
        .buttonStyle(Press()).accessibilityLabel(muted ? say("Turn sound on", "Mettre le son") : say("Turn sound off", "Couper le son"))
    }
}

/// Vidéo dans une page : elle joue sans le son dès qu'on la voit.
struct QuietVideo: View {
    let w: Node, radius: CGFloat
    @State private var seen = false
    @State private var muted = true
    @State private var bursts = 0

    var body: some View {
        let film = Film(src: w.text("src"), playing: seen, muted: muted, fill: true).allowsHitTesting(false)
        Group {
            if w.has("ratio") {
                Color.black.aspectRatio(w.number("ratio"), contentMode: .fit).overlay { film }
            } else {
                Color.black.frame(height: w.number("height")).overlay { film }
            }
        }
        .clipShape(RoundedRectangle(cornerRadius: radius)).contentShape(Rectangle())
        .modifier(Touches(
            once: w.id("click").map { id in { Bridge.shared.click(id) } },
            twice: w.id("double").map { id in { bursts += 1; Bridge.shared.click(id) } }
        ))
        .accessibilityElement().accessibilityLabel(say("Video", "Vidéo")).accessibilityAddTraits(.isButton)
        .overlay(alignment: .bottomTrailing) { SoundButton(muted: $muted).padding(6) }
        .overlay { Burst(count: bursts) }
        .modifier(Seen(part: 0.5) { seen = $0 })
        .onDisappear { seen = false }
    }
}

/// Une vidéo par écran, qu'on fait défiler vers le haut.
struct Reels: View {
    let w: Node, top: CGFloat, bottom: CGFloat
    @State private var shown: Int?
    @State private var muted = true

    var body: some View {
        let items = w.nodes()
        GeometryReader { area in
            ScrollView(showsIndicators: false) {
                LazyVStack(spacing: 0) {
                    ForEach(items.indices, id: \.self) { i in
                        ReelPage(w: items[i], here: (shown ?? 0) == i, top: top, bottom: bottom, muted: $muted)
                            .frame(width: area.size.width, height: area.size.height)
                    }
                }
                .scrollTargetLayout()
            }
            .scrollTargetBehavior(.paging).scrollPosition(id: $shown)
        }
        .background(.black)
    }
}

private struct ReelPage: View {
    let w: Node, here: Bool, top: CGFloat, bottom: CGFloat
    @Binding var muted: Bool
    @State private var paused = false
    @State private var bursts = 0
    @Environment(\.theme) private var theme

    var body: some View {
        let words = w.nodes(), actions = w.nodes("actions")
        ZStack {
            Film(src: w.text("src"), playing: here && !paused, muted: muted, fill: false).allowsHitTesting(false)
            Color.clear.contentShape(Rectangle())
                .modifier(Touches(once: { paused.toggle() }, twice: w.id("double").map { id in { bursts += 1; Bridge.shared.click(id) } }))
                .accessibilityElement().accessibilityLabel(say("Video", "Vidéo"))
            if paused { Icon(path: "M8 5v14l11-7z", size: 78).foregroundStyle(.white.opacity(0.8)).allowsHitTesting(false) }
            Burst(count: bursts)
        }
        .overlay(alignment: .bottomLeading) {
            VStack(alignment: .leading, spacing: 6) { ForEach(words.indices, id: \.self) { NodeView(w: words[$0]) } }
                .frame(maxWidth: .infinity, alignment: .leading).padding(12)
                .background(.black.opacity(0.45), in: RoundedRectangle(cornerRadius: 18))
                .padding(EdgeInsets(top: 0, leading: 14, bottom: bottom + 12, trailing: 76))
                .environment(\.cardInk, .white).environment(\.heading, 150)
        }
        .overlay(alignment: .bottomTrailing) {
            VStack(spacing: 8) {
                ForEach(actions.indices, id: \.self) { i in
                    let on = actions[i].flag("active")
                    Button { Bridge.shared.click(actions[i].id("click")) } label: {
                        VStack(spacing: 1) {
                            Icon(path: actions[i].text("icon"), size: 29, filled: on).foregroundStyle(on ? theme.accent : .white)
                            Text(actions[i].text("label")).font(theme.type(12, .semibold)).lineLimit(1).foregroundStyle(.white)
                        }
                        .frame(width: 58).frame(minHeight: 54)
                    }
                    .buttonStyle(Press()).accessibilityLabel(actions[i].text("label"))
                }
            }
            .padding(.trailing, 8).padding(.bottom, bottom + 12)
        }
        // Le son, en haut : loin des gestes du pouce.
        .overlay(alignment: .topTrailing) { SoundButton(muted: $muted, size: 44).padding(12).padding(.top, top) }
        .onChange(of: here) { paused = false }
    }
}
