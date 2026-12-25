import SwiftUI

@main
struct PRustApp: App {
    @UIApplicationDelegateAdaptor(Delegate.self) private var delegate

    var body: some Scene { WindowGroup { RootView() } }
}

struct RootView: View {
    @ObservedObject private var bridge = Bridge.shared
    @Environment(\.colorScheme) private var scheme

    var body: some View {
        let theme = Theme(bridge.state.node("theme") ?? Node(fields: [:]), dark: scheme == .dark)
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
        .font(theme.type(16))
        .tint(theme.accent)
        .background(theme.background.ignoresSafeArea())
        .environment(\.theme, theme)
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
    @State private var entered = false
    @State private var keyboard = false

    var body: some View {
        let cover = w.node("cover")
        let children = w.nodes()
        let bubbles = children.contains { $0.type == "bubble" }
        let stick = w.flag("stick")
        ScrollViewReader { scroll in
            ScrollView {
                VStack(spacing: 0) {
                    if let cover { CoverView(w: w, art: cover) }
                    VStack(alignment: .leading, spacing: bubbles ? 7 : 16) {
                        ForEach(children.indices, id: \.self) { i in
                            let section = children[i].type == "text" && children[i].text("style") == "heading"
                            NodeView(w: children[i], section: section).padding(.top, section ? 8 : 0)
                        }
                    }
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .padding(EdgeInsets(top: cover == nil ? 10 : 28, leading: 20, bottom: 28, trailing: 20))
                    .background {
                        if cover != nil {
                            UnevenRoundedRectangle(topLeadingRadius: 30, topTrailingRadius: 30).fill(theme.background)
                        }
                    }
                    .padding(.top, cover == nil ? 0 : -30)
                    .opacity(entered ? 1 : 0)
                    .offset(y: entered ? 0 : 12)
                    Color.clear.frame(height: 1).id("fin")
                }
            }
            .scrollDismissesKeyboard(.interactively)
            .defaultScrollAnchor(stick ? .bottom : .top)
            .onChange(of: children.count) { if stick { withAnimation { scroll.scrollTo("fin", anchor: .bottom) } } }
            .onChange(of: keyboard) {
                if stick { DispatchQueue.main.asyncAfter(deadline: .now() + 0.1) { scroll.scrollTo("fin", anchor: .bottom) } }
            }
            .ignoresSafeArea(.container, edges: cover == nil ? [] : .top)
            .safeAreaInset(edge: .top, spacing: 0) { if cover == nil { TitleBar(w: w).background(theme.background) } }
            .safeAreaInset(edge: .bottom, spacing: 0) { Dock(footer: w.nodes("footer"), tabs: keyboard ? [] : w.nodes("tabs")) }
        }
        .onAppear { withAnimation(calm ? nil : .easeOut(duration: 0.28)) { entered = true } }
        .onReceive(NotificationCenter.default.publisher(for: UIResponder.keyboardWillShowNotification)) { _ in keyboard = true }
        .onReceive(NotificationCenter.default.publisher(for: UIResponder.keyboardWillHideNotification)) { _ in keyboard = false }
        .simultaneousGesture(
            // Le geste habituel : glisser depuis le bord gauche pour revenir.
            DragGesture(minimumDistance: 20).onEnded { drag in
                if drag.startLocation.x < 25, drag.translation.width > 90 { Bridge.shared.click(w.id("back")) }
            }
        )
        .alert(
            w.node("dialog")?.text("title") ?? "",
            isPresented: Binding(get: { w.node("dialog") != nil }, set: { _ in }),
            presenting: w.node("dialog")
        ) { dialog in
            Button(dialog.text("cancel"), role: .cancel) { Bridge.shared.click(dialog.id("no")) }
            Button(dialog.text("confirm")) { Bridge.shared.click(dialog.id("yes")) }
        } message: { Text($0.text("text")) }
    }
}

struct RoundButton: View {
    let path: String, label: String
    let action: () -> Void
    @Environment(\.theme) private var theme

    var body: some View {
        Button(action: action) {
            Icon(path: path).frame(width: 46, height: 46).background(theme.surface, in: Circle())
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

struct TitleBar: View {
    let w: Node
    @Environment(\.theme) private var theme

    var body: some View {
        HStack(spacing: 12) {
            if let back = w.id("back") { RoundButton(path: backPath, label: "Retour") { Bridge.shared.click(back) } }
            VStack(alignment: .leading, spacing: 1) {
                Text(w.text("title")).font(theme.type(28, .heavy)).tracking(-0.5).accessibilityAddTraits(.isHeader)
                if !w.text("subtitle").isEmpty { Text(w.text("subtitle")).font(theme.type(15)).foregroundStyle(theme.soft) }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            if let action = w.node("action") {
                RoundButton(path: action.text("icon"), label: action.text("label")) { Bridge.shared.click(action.id("click")) }
            }
        }
        .padding(EdgeInsets(top: 10, leading: 20, bottom: 6, trailing: 20))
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
                            Text("\(badge)").font(theme.type(12, .bold)).foregroundStyle(Color(hex: theme.dark ? "#3a0a04" : "#ffffff"))
                                .padding(.horizontal, 5).frame(minWidth: 19, minHeight: 19)
                                .background(Color(hex: theme.dark ? "#ff8b78" : "#d43c2a"), in: Capsule())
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
