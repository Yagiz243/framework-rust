import MapKit
import SwiftUI

@main
struct PRustApp: App {
    @UIApplicationDelegateAdaptor(Delegate.self) private var delegate

    var body: some Scene { WindowGroup { RootView() } }
}

struct RootView: View {
    @ObservedObject private var bridge = Bridge.shared
    @Environment(\.colorScheme) private var scheme
    @Environment(\.scenePhase) private var phase

    var body: some View {
        let choice = bridge.state.node("theme") ?? Node(fields: [:])
        let night = choice.has("night") ? choice.flag("night") : nil
        let theme = Theme(choice, dark: night ?? (scheme == .dark))
        let root = bridge.state.node("root") ?? Node(fields: [:])
        Group {
            if root.type == "screen" {
                // Un nouvel écran repart du haut et arrive avec une petite animation.
                ScreenView(w: root).id(root.text("title") + (root.node("cover") == nil ? "" : "+")).environment(\.inScreen, true)
            } else {
                GeometryReader { area in
                    ScrollView {
                        NodeView(w: root).frame(maxWidth: 400).padding(20)
                            .frame(maxWidth: .infinity, minHeight: area.size.height)
                    }
                    .scrollBounceBehavior(.basedOnSize)
                }
            }
        }
        .foregroundStyle(theme.ink)
        .font(theme.style("body"))
        .tint(theme.accent)
        .background(theme.background.ignoresSafeArea())
        .environment(\.theme, theme)
        .preferredColorScheme(night.map { $0 ? .dark : .light })
        .onChange(of: phase) { old, now in
            if now == .background { bridge.visible(false) } else if now == .active, old != .active { bridge.visible(true) }
        }
    }
}

/// En revenant en arrière, on retrouve chaque écran là où on l'avait laissé.
@MainActor
enum Places {
    static var back = false
    static var offsets: [String: CGFloat] = [:]

    /// Un écran se reconnaît à son titre et à l'onglet choisi en haut.
    static func of(_ w: Node) -> String {
        let tabs = w.nodes().first { $0.type == "chips" && $0.flag("lines") }
        return w.text("title") + "#\(tabs?.nodes().firstIndex { $0.flag("selected") } ?? -1)"
    }
}

/// Retrouve la vraie page qui défile, pour garder sa place et remonter en haut.
struct Finder: UIViewRepresentable {
    let place: String
    let hold: Hold

    final class Probe: UIView {
        var found: ((UIScrollView) -> Void)?

        override func didMoveToWindow() {
            super.didMoveToWindow()
            var view: UIView? = window == nil ? nil : self
            while let next = view, !(next is UIScrollView) { view = next.superview }
            if let scroll = view as? UIScrollView { found?(scroll) }
        }
    }

    func makeUIView(context: Context) -> Probe {
        let probe = Probe(), place = place, hold = hold
        probe.isUserInteractionEnabled = false
        probe.found = { scroll in
            hold.scroll = scroll
            let kept = Places.back ? Places.offsets[place] : nil
            hold.watch = scroll.observe(\.contentOffset) { scroll, _ in
                MainActor.assumeIsolated { Places.offsets[place] = scroll.contentOffset.y }
            }
            guard let kept else { return }
            // La page se remplit au fur et à mesure : on insiste un peu.
            for wait in [0.0, 0.05, 0.15] {
                DispatchQueue.main.asyncAfter(deadline: .now() + wait) { scroll.setContentOffset(CGPoint(x: 0, y: kept), animated: false) }
            }
        }
        return probe
    }

    func updateUIView(_ view: Probe, context: Context) {}
}

@MainActor
final class Hold {
    weak var scroll: UIScrollView?
    var watch: NSKeyValueObservation?
    /// Le début du geste en cours, et s'il nous appartient.
    var start = CGPoint(x: -1, y: -1)
    var ours = false

    func toTop() {
        guard let scroll else { return }
        scroll.setContentOffset(CGPoint(x: 0, y: -scroll.adjustedContentInset.top), animated: true)
    }

    /// Vrai si le doigt est posé sur quelque chose qui glisse déjà de côté.
    static func busy(_ point: CGPoint) -> Bool {
        func search(_ view: UIView) -> Bool {
            if view.isHidden || view.alpha < 0.01 { return false }
            let inside = view.convert(view.bounds, to: nil).contains(point)
            if inside, view is MKMapView || view is UISlider { return true }
            if inside, let scroll = view as? UIScrollView, scroll.contentSize.width > scroll.bounds.width + 1, scroll.isScrollEnabled { return true }
            return view.subviews.contains(where: search)
        }
        return Device.window.map(search) ?? false
    }
}

let backPath = "M20 11H7.83l5.59-5.59L12 4l-8 8 8 8 1.41-1.41L7.83 13H20z"
let nextPath = "M10 6L8.59 7.41 13.17 12l-4.58 4.59L10 18l6-6z"
let morePath = "M19 13h-6v6h-2v-6H5v-2h6V5h2v6h6z"
let lessPath = "M19 13H5v-2h14z"

struct ScreenView: View {
    let w: Node
    @Environment(\.theme) private var theme
    @Environment(\.accessibilityReduceMotion) private var calm
    @State private var keyboard = false
    @State private var hold = Hold()
    /// La page qui arrive après un balayage, encore sur le côté.
    @State private var arrive: CGFloat = 0
    @State private var swiped = false
    @GestureState(resetTransaction: Transaction(animation: .easeOut(duration: 0.24))) private var drag: CGFloat = 0
    @State private var panel: [Node] = []

    var body: some View {
        let children = w.nodes(), footer = w.nodes("footer"), tabs = w.nodes("tabs")
        let story = children.first { $0.type == "story" }, films = children.first { $0.type == "reels" }
        let floating = theme.glass && !tabs.isEmpty && footer.isEmpty
        Group {
            if let story {
                StoryView(w: story, paused: w.has("sheet")).background(.black).environment(\.colorScheme, .dark).statusBarHidden()
            } else if let films {
                ZStack(alignment: .bottom) {
                    VStack(spacing: 0) {
                        if !w.flag("bare") { TitleBar(w: w) }
                        ForEach(children.indices, id: \.self) { i in
                            if children[i].type == "chips", !w.flag("bare") {
                                Chips(w: children[i], side: 16, night: true).padding(.vertical, children[i].flag("lines") ? 0 : 10)
                            }
                        }
                        .background(.black)
                        Reels(w: films, top: w.flag("bare") ? topInset : 0, bottom: floating ? 70 + bottomInset : 0).offset(x: drag + arrive).background(.black)
                            .overlay(alignment: .topLeading) {
                                if w.flag("bare"), let back = w.id("back") {
                                    Button { Bridge.shared.leave(back) } label: {
                                        Icon(path: backPath, size: 23).foregroundStyle(.white).frame(width: 44, height: 44).background(.black.opacity(0.45), in: Circle())
                                    }
                                    .buttonStyle(Press()).padding(12).padding(.top, topInset).accessibilityLabel(say("Back", "Retour"))
                                }
                            }
                    }
                    // La vidéo passe sous l'heure ; seuls les boutons s'en écartent.
                    .ignoresSafeArea(.container, edges: w.flag("bare") ? .vertical : .bottom)
                    if floating { FloatingTabs(tabs: tabs) {} } else { Dock(footer: footer, tabs: tabs) }
                }
            } else {
                PageView(w: w, hold: hold, shift: drag + arrive, quiet: swiped).id(Places.of(w))
                    .safeAreaInset(edge: .top, spacing: 0) {
                        VStack(spacing: 0) {
                            if w.node("cover") == nil { TitleBar(w: w).background(theme.background) }
                            if w.has("ribbon") { Ribbon(w: w) }
                        }
                    }
                    .safeAreaInset(edge: .bottom, spacing: 0) {
                        if floating {
                            if !keyboard { FloatingTabs(tabs: tabs, again: hold.toTop) }
                        } else {
                            Dock(footer: footer, tabs: keyboard ? [] : tabs)
                        }
                    }
                    .overlay(alignment: .bottomTrailing) { if let round = w.nodes("floating").first, !keyboard { fab(round).padding(.bottom, floating ? 84 : 16) } }
            }
        }
        .overlay(alignment: .bottom) { Notice(text: w.text("notice")).padding(.bottom, tabs.isEmpty ? 24 : 88) }
        .onReceive(NotificationCenter.default.publisher(for: UIResponder.keyboardWillShowNotification)) { _ in keyboard = true }
        .onReceive(NotificationCenter.default.publisher(for: UIResponder.keyboardWillHideNotification)) { _ in keyboard = false }
        .simultaneousGesture(sideways, including: story == nil ? .all : .subviews)
        .sheet(isPresented: Binding(get: { w.has("sheet") }, set: { if !$0, w.has("sheet") { Bridge.shared.click(w.id("sheet_close"), sure: true) } })) {
            // Pendant la fermeture, le panneau garde son contenu.
            PanelView(nodes: w.has("sheet") ? w.nodes("sheet") : panel)
                .environment(\.theme, theme).foregroundStyle(theme.ink).font(theme.style("body")).tint(theme.accent)
                .environment(\.cardInk, nil).environment(\.inScreen, true).environment(\.inPanel, true)
        }
        .onChange(of: w.has("sheet"), initial: true) { if w.has("sheet") { panel = w.nodes("sheet") } }
        .alert(
            w.node("dialog")?.text("title") ?? "",
            isPresented: Binding(get: { w.node("dialog") != nil }, set: { _ in }),
            presenting: w.node("dialog")
        ) { dialog in
            Button(dialog.text("cancel"), role: .cancel) { Bridge.shared.click(dialog.id("no")) }
            Button(dialog.text("confirm")) { Bridge.shared.click(dialog.id("yes")) }
        } message: { Text($0.text("text")) }
    }

    private var bottomInset: CGFloat { Device.window?.safeAreaInsets.bottom ?? 0 }
    private var topInset: CGFloat { Device.window?.safeAreaInsets.top ?? 0 }

    private func fab(_ round: Node) -> some View {
        Button { Bridge.shared.click(round.id("click")) } label: {
            Icon(path: round.text("icon"), size: 27).foregroundStyle(theme.onFill).frame(width: 62, height: 62)
                .background(theme.fill, in: Circle()).shadow(color: .black.opacity(0.25), radius: 8, y: 3)
        }
        .buttonStyle(Press()).padding(.trailing, 16).accessibilityLabel(round.text("label"))
    }

    // Glisser de côté : depuis le bord gauche pour revenir, ailleurs pour changer d'onglet.

    private func neighbour(_ way: Int) -> Node? {
        guard let all = w.nodes().first(where: { $0.type == "chips" && $0.flag("swipe") })?.nodes(),
              let here = all.firstIndex(where: { $0.flag("selected") }), all.indices.contains(here + way)
        else { return nil }
        return all[here + way]
    }

    /// Décide une fois par geste : de côté, sur la page, et pas sur une rangée qui glisse déjà.
    private func mine(_ value: DragGesture.Value) -> Bool {
        if hold.start != value.startLocation {
            hold.start = value.startLocation
            let edge = w.id("back") != nil && value.startLocation.x < 25
            hold.ours = !edge && abs(value.translation.width) > abs(value.translation.height) * 1.4 && !w.has("sheet")
                && w.nodes().contains { $0.type == "chips" && $0.flag("swipe") } && !Hold.busy(value.startLocation)
        }
        if hold.ours { Bridge.shared.swiped = Date() }
        return hold.ours
    }

    private var sideways: some Gesture {
        DragGesture(minimumDistance: 16, coordinateSpace: .global)
            .updating($drag) { value, shift, _ in
                guard mine(value) else { return }
                let x = value.translation.width
                shift = neighbour(x < 0 ? 1 : -1) == nil ? x / 4 : x
            }
            .onEnded { value in
                let x = value.translation.width
                if let back = w.id("back"), value.startLocation.x < 25, x > 90, abs(value.translation.height) < x { return Bridge.shared.leave(back) }
                guard mine(value) else { return }
                let way = x < 0 ? 1 : -1, wide = UIScreen.main.bounds.width
                guard let next = neighbour(way), abs(x) > wide * 0.28 || abs(value.predictedEndTranslation.width) > wide * 0.6 else { return }
                swiped = true
                if !calm { arrive = CGFloat(way) * wide }
                Bridge.shared.click(next.id("click"), sure: true)
                DispatchQueue.main.async { withAnimation(.easeOut(duration: 0.24)) { arrive = 0 } }
                DispatchQueue.main.asyncAfter(deadline: .now() + 0.4) { swiped = false }
            }
    }
}

/// Le contenu d'un écran, qui défile.
struct PageView: View {
    let w: Node, hold: Hold, shift: CGFloat, quiet: Bool
    @Environment(\.theme) private var theme
    @Environment(\.accessibilityReduceMotion) private var calm
    @State private var entered = false

    private struct Part: Identifiable {
        let id: Int
        var head: Node?
        var rows: [(id: Int, node: Node)] = []
    }

    /// Des onglets soulignés restent en haut pendant que la page défile : chacun ouvre une partie.
    private var parts: [Part] {
        var parts = [Part(id: -1)]
        for (i, child) in w.nodes().enumerated() {
            if child.type == "chips", child.flag("lines") {
                parts.append(Part(id: i, head: child))
            } else {
                parts[parts.count - 1].rows.append((i, child))
            }
        }
        return parts.filter { $0.head != nil || !$0.rows.isEmpty }
    }

    var body: some View {
        let cover = w.node("cover"), children = w.nodes(), stick = w.flag("stick")
        let bubbles = children.contains { $0.type == "bubble" }, gap: CGFloat = bubbles ? 7 : theme.compact ? 14 : 16
        let parts = parts, lazy = cover == nil && !stick && (parts.contains { $0.head != nil } || children.contains { $0.heavy })
        let above: CGFloat = children.first.map { $0.type == "banner" || $0.type == "chips" && $0.flag("lines") } == true ? 0 : 10
        ScrollViewReader { scroll in
            ScrollView {
                if lazy {
                    LazyVStack(alignment: .leading, spacing: gap, pinnedViews: .sectionHeaders) {
                        ForEach(parts) { part in
                            Section {
                                ForEach(part.rows, id: \.id) { piece($0.node).offset(x: shift) }
                            } header: {
                                if let head = part.head {
                                    Chips(w: head, side: side).background(theme.background).offset(x: head.flag("swipe") ? 0 : shift)
                                }
                            }
                        }
                    }
                    .padding(.top, above).padding(.bottom, w.nodes("floating").isEmpty ? 28 : 78)
                    .opacity(entered || quiet ? 1 : 0)
                    .background { Finder(place: Places.of(w), hold: hold) }
                } else {
                    VStack(spacing: 0) {
                        if let cover { CoverView(w: w, art: cover) }
                        VStack(alignment: .leading, spacing: gap) { ForEach(children.indices, id: \.self) { piece(children[$0]) } }
                            .frame(maxWidth: .infinity, alignment: .leading)
                            .padding(.top, cover == nil ? above : 28).padding(.bottom, w.nodes("floating").isEmpty ? 28 : 78)
                            .background {
                                if cover != nil {
                                    UnevenRoundedRectangle(topLeadingRadius: 30, topTrailingRadius: 30).fill(theme.background)
                                }
                            }
                            .padding(.top, cover == nil ? 0 : -30)
                            .opacity(entered || quiet ? 1 : 0)
                            .offset(y: entered || quiet ? 0 : 12)
                        Color.clear.frame(height: 1).id("fin")
                    }
                    .background { Finder(place: Places.of(w), hold: hold) }
                }
            }
            .scrollDismissesKeyboard(.interactively)
            .scrollDisabled(shift != 0)
            .defaultScrollAnchor(stick ? .bottom : .top)
            .modifier(Refresh(click: w.id("refresh")))
            .onChange(of: children.count) { if stick { withAnimation { scroll.scrollTo("fin", anchor: .bottom) } } }
            .onReceive(NotificationCenter.default.publisher(for: UIResponder.keyboardDidShowNotification)) { _ in
                if stick { withAnimation { scroll.scrollTo("fin", anchor: .bottom) } }
            }
            .ignoresSafeArea(.container, edges: cover == nil ? [] : .top)
        }
        .onAppear { withAnimation(calm ? nil : .easeOut(duration: 0.28)) { entered = true } }
    }

    private var side: CGFloat { theme.compact ? 16 : 20 }

    /// Chaque morceau de la page, avec sa marge. Les rangées qui défilent vont jusqu'au bord.
    private func piece(_ child: Node) -> some View {
        let type = child.type, section = type == "text" && child.text("style") == "heading"
        let wide = type == "chips" || type == "banner" || type == "strip" && !child.flag("paged") || type == "grid" && child.flag("tight")
        return NodeView(w: child, section: section).padding(.top, section ? 8 : 0)
            .padding(.horizontal, wide ? 0 : side).environment(\.side, wide ? side : 0)
    }
}

/// Tirer la page vers le bas demande des nouvelles.
private struct Refresh: ViewModifier {
    let click: Int?

    func body(content: Content) -> some View {
        if let click {
            content.refreshable {
                Bridge.shared.click(click)
                try? await Task.sleep(for: .seconds(1.1))
            }
        } else {
            content
        }
    }
}

/// Le panneau qui monte du bas, à la hauteur de son contenu.
struct PanelView: View {
    let nodes: [Node]
    @Environment(\.theme) private var theme
    @State private var height: CGFloat = 320

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 8) { ForEach(nodes.indices, id: \.self) { NodeView(w: nodes[$0]) } }
                .padding(EdgeInsets(top: 28, leading: 18, bottom: 20, trailing: 18))
                .background { GeometryReader { area in Color.clear.onChange(of: area.size.height, initial: true) { _, now in height = now } } }
        }
        .scrollBounceBehavior(.basedOnSize)
        .presentationDetents([.height(min(height, UIScreen.main.bounds.height * 0.88))]).presentationDragIndicator(.visible)
        .presentationBackground(theme.surface).presentationCornerRadius(28)
    }
}

struct Notice: View {
    let text: String
    @Environment(\.theme) private var theme

    var body: some View {
        if !text.isEmpty {
            Text(text).font(theme.type(14, .semibold)).foregroundStyle(theme.dark ? Color(hex: "#161616") : .white)
                .padding(.horizontal, 18).padding(.vertical, 12)
                .background(Color(hex: theme.dark ? "#f1f1f1" : "#1f1f1f"), in: RoundedRectangle(cornerRadius: 16))
                .shadow(color: .black.opacity(0.25), radius: 8, y: 3).padding(.horizontal, 16)
                .onAppear { UIAccessibility.post(notification: .announcement, argument: text) }
        }
    }
}

/// Les onglets du bas, dans une barre arrondie qui flotte.
struct FloatingTabs: View {
    let tabs: [Node]
    let again: () -> Void
    @Environment(\.theme) private var theme

    var body: some View {
        HStack(spacing: 0) {
            ForEach(tabs.indices, id: \.self) { i in
                let t = tabs[i], here = t.flag("selected"), badge = Int(t.number("badge"))
                Button {
                    if here { again() }
                    Bridge.shared.click(t.id("click"))
                } label: {
                    VStack(spacing: 2) {
                        Icon(path: t.text("icon")).overlay(alignment: .topTrailing) { if badge > 0 { Dot(text: "\(badge)").offset(x: 12, y: -5) } }
                        Text(t.text("label")).font(theme.type(10.5, .semibold)).lineLimit(1)
                    }
                    .foregroundStyle(here ? theme.accent : theme.soft).frame(maxWidth: .infinity, maxHeight: .infinity)
                }
                .buttonStyle(Press()).accessibilityLabel(t.text("label")).accessibilityValue(badge > 0 ? "\(badge)" : "")
                .accessibilityAddTraits(here ? .isSelected : [])
            }
        }
        .padding(.horizontal, 6).frame(height: 62)
        .background(theme.surface.opacity(0.95), in: Capsule())
        .overlay { Capsule().strokeBorder(theme.line, lineWidth: 0.8) }
        .shadow(color: .black.opacity(0.18), radius: 10, y: 4)
        .padding(.horizontal, 14).padding(.bottom, (Device.window?.safeAreaInsets.bottom ?? 0) > 0 ? -8 : 8)
    }
}

struct RoundButton: View {
    let path: String, label: String
    let action: () -> Void
    @Environment(\.theme) private var theme

    var body: some View {
        Button(action: action) {
            Icon(path: path).frame(width: theme.pill ? 44 : 46, height: theme.pill ? 44 : 46).background(theme.surface, in: Circle())
                .overlay { if theme.pill { Circle().strokeBorder(theme.line) } }
        }
        .buttonStyle(Press())
        .accessibilityLabel(label)
    }
}

/// Un léger recul pendant l'appui.
struct Press: ButtonStyle {
    func makeBody(configuration: Configuration) -> some View {
        configuration.label.contentShape(Rectangle())
            .scaleEffect(configuration.isPressed ? 0.975 : 1)
            .animation(.easeOut(duration: 0.12), value: configuration.isPressed)
    }
}

/// Une barre fine qui reste sous le titre, comme un appel en cours.
struct Ribbon: View {
    let w: Node
    @Environment(\.theme) private var theme

    var body: some View {
        Button { Bridge.shared.click(w.id("ribbon_click")) } label: {
            Text(w.text("ribbon")).font(.system(size: 14.5, weight: .semibold)).lineLimit(1)
                .frame(maxWidth: .infinity, minHeight: 44, alignment: .leading).padding(.horizontal, 20)
                .background(theme.fill).foregroundStyle(theme.onFill)
        }
    }
}

struct TitleBar: View {
    let w: Node
    @Environment(\.theme) private var theme

    var body: some View {
        let header = w.nodes("header")
        if !header.isEmpty || theme.glass {
            VStack(spacing: 0) {
                HStack(spacing: 8) {
                    if let back = w.id("back") { RoundButton(path: backPath, label: say("Back", "Retour")) { Bridge.shared.leave(back) } }
                    if header.isEmpty {
                        VStack(alignment: .leading, spacing: 0) {
                            Text(w.text("title")).font(theme.style("title")).lineLimit(1).accessibilityAddTraits(.isHeader)
                            if !w.text("subtitle").isEmpty { Text(w.text("subtitle")).font(theme.style("caption")).foregroundStyle(theme.soft).lineLimit(1) }
                        }
                        .frame(maxWidth: .infinity, alignment: .leading)
                        action
                    } else {
                        ForEach(header.indices, id: \.self) { i in
                            if header[i].type == "text" {
                                Text(header[i].text("value")).font(theme.type(21, .bold)).lineLimit(1).frame(maxWidth: .infinity, alignment: .leading)
                                    .accessibilityAddTraits(.isHeader)
                            } else if header[i].fixed {
                                NodeView(w: header[i])
                            } else {
                                NodeView(w: header[i], gap: 1).frame(minWidth: 0, maxWidth: .infinity)
                            }
                        }
                    }
                }
                .padding(.horizontal, 16).frame(minHeight: 62)
                theme.line.frame(height: 1)
            }
            .background(theme.surface.ignoresSafeArea(edges: .top))
        } else {
            HStack(spacing: 12) {
                if let back = w.id("back") { RoundButton(path: backPath, label: say("Back", "Retour")) { Bridge.shared.leave(back) } }
                VStack(alignment: .leading, spacing: 1) {
                    Text(w.text("title")).font(theme.style("title")).tracking(-0.5).accessibilityAddTraits(.isHeader)
                    if !w.text("subtitle").isEmpty { Text(w.text("subtitle")).font(theme.type(15)).foregroundStyle(theme.soft) }
                }
                .frame(maxWidth: .infinity, alignment: .leading)
                action
            }
            .padding(EdgeInsets(top: 10, leading: 20, bottom: 6, trailing: 20))
        }
    }

    @ViewBuilder private var action: some View {
        if let action = w.node("action") {
            RoundButton(path: action.text("icon"), label: action.text("label")) { Bridge.shared.click(action.id("click")) }
        }
    }
}

struct CoverView: View {
    let w: Node, art: Node
    @Environment(\.theme) private var theme

    var body: some View {
        VStack(spacing: 0) {
            ArtView(art: art).frame(maxWidth: 290).padding(.horizontal, 30).padding(.bottom, 20)
            Text(w.text("title")).font(theme.type(40, .heavy)).tracking(-1).accessibilityAddTraits(.isHeader)
            Text(w.text("subtitle")).font(theme.type(17)).opacity(0.88).padding(.top, 6)
        }
        .multilineTextAlignment(.center)
        .foregroundStyle(theme.onHero)
        .frame(maxWidth: .infinity)
        .padding(EdgeInsets(top: topInset + 24, leading: 24, bottom: 58, trailing: 24))
        // Déborde vers le haut quand on tire l'écran vers le bas.
        .background(alignment: .bottom) { theme.hero.frame(height: 2000) }
    }

    private var topInset: CGFloat {
        let scenes = UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }
        return scenes.first?.keyWindow?.safeAreaInsets.top ?? 50
    }
}

struct Dock: View {
    let footer: [Node], tabs: [Node]
    @Environment(\.theme) private var theme

    var body: some View {
        if !footer.isEmpty || !tabs.isEmpty {
            VStack(spacing: 0) {
                theme.line.frame(height: 1)
                if !footer.isEmpty {
                    VStack(spacing: 10) { ForEach(footer.indices, id: \.self) { NodeView(w: footer[$0]) } }
                        .padding(.horizontal, 20).padding(.vertical, 12)
                }
                if !tabs.isEmpty {
                    if !footer.isEmpty { theme.line.frame(height: 1) }
                    HStack(spacing: 0) { ForEach(tabs.indices, id: \.self) { tab(tabs[$0]) } }
                        .padding(.horizontal, 8).padding(.top, 7)
                }
            }
            .background(theme.surface.ignoresSafeArea(edges: .bottom))
        }
    }

    private func tab(_ t: Node) -> some View {
        let selected = t.flag("selected"), badge = Int(t.number("badge"))
        return Button { Bridge.shared.click(t.id("click")) } label: {
            VStack(spacing: 3) {
                Icon(path: t.text("icon"), size: 25)
                    .overlay(alignment: .topTrailing) {
                        if badge > 0 {
                            Text("\(badge)").font(theme.type(12, .bold)).foregroundStyle(theme.onFill)
                                .padding(.horizontal, 5).frame(minWidth: 19, minHeight: 19)
                                .background(theme.fill, in: Capsule())
                                .offset(x: 10, y: -6)
                        }
                    }
                Text(t.text("label")).font(theme.type(12.5, selected ? .bold : .semibold)).lineLimit(1)
            }
            .foregroundStyle(selected ? theme.accent : theme.soft)
            .frame(maxWidth: .infinity, minHeight: 50)
        }
        .buttonStyle(Press())
        .accessibilityLabel(t.text("label"))
        .accessibilityValue(badge > 0 ? "\(badge)" : "")
        .accessibilityAddTraits(selected ? .isSelected : [])
    }
}
