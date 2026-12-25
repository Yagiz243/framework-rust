import MapKit
import SwiftUI

/// Dessine un composant décrit par Rust.
struct NodeView: View {
    let w: Node
    var section = false
    var gap: CGFloat?
    @Environment(\.theme) private var theme
    @Environment(\.inScreen) private var inScreen
    @Environment(\.cardInk) private var cardInk

    private var ink: Color { cardInk ?? theme.ink }

    private var large: RoundedRectangle { RoundedRectangle(cornerRadius: theme.radius) }
    private var medium: RoundedRectangle { RoundedRectangle(cornerRadius: theme.radius * 0.8) }
    private var small: RoundedRectangle { RoundedRectangle(cornerRadius: theme.radius * 0.72) }

    var body: some View {
        if w.text("enter").isEmpty {
            content
        } else {
            content.modifier(Entering(name: w.text("enter"))).id(w.type)
        }
    }

    @ViewBuilder private var content: some View {
        switch w.type {
        case "column":
            VStack(alignment: inScreen ? .leading : .center, spacing: gap ?? (inScreen ? 16 : 20)) { items(w.nodes()) }
                .frame(maxWidth: .infinity, alignment: inScreen ? .leading : .center)
        case "row": row
        case "list":
            VStack(spacing: 10) { items(w.nodes()) }
        case "grid":
            let children = w.nodes()
            LazyVGrid(columns: Array(repeating: GridItem(.flexible(), spacing: 14, alignment: .top), count: 2), spacing: 14) { items(children) }
        case "divider":
            theme.line.frame(height: 1)
        case "loading":
            ProgressView().controlSize(.large).frame(maxWidth: .infinity).padding(14).accessibilityLabel("Chargement")
        case "text": label
        case "pair":
            let strong = w.flag("strong")
            HStack(spacing: 16) {
                Text(w.text("label")).opacity(strong ? 1 : 0.78).frame(maxWidth: .infinity, alignment: .leading)
                Text(w.text("value"))
            }
            .font(theme.type(strong ? 19 : 16, strong ? .heavy : .regular))
        case "tag":
            Text(w.text("label")).font(theme.type(13, .semibold)).lineLimit(1).fixedSize()
                .padding(.horizontal, 11).padding(.vertical, 5)
                .background(theme.accent.opacity(0.13), in: Capsule())
        case "avatar":
            Text(w.text("label")).font(theme.type(23, .heavy)).foregroundStyle(theme.onAccent)
                .frame(width: 64, height: 64).background(theme.accent, in: Circle()).accessibilityHidden(true)
        case "time":
            Text(clock(w.number("at"))).font(theme.type(13)).opacity(0.7).fixedSize()
        case "bubble": bubble
        case "picture": picture
        case "photo":
            let size = w.number("size")
            PhotoView(name: w.text("photo"), whole: w.flag("whole"))
                .frame(maxWidth: size > 0 ? size : .infinity)
                .frame(height: size > 0 ? size : w.number("height"))
                .background(w.flag("whole") ? Color.clear : theme.surface).clipShape(small).contentShape(small)
                .onTapGesture { Bridge.shared.click(w.id("click")) }
        case "audio": AudioView(src: w.text("src"), seconds: w.number("seconds"))
        case "video": VideoBox(src: w.text("src")).frame(height: w.number("height")).clipShape(small)
        case "map": map
        case "button": button
        case "icon_button":
            let primary = w.flag("primary"), click = w.id("click")
            Button { Bridge.shared.click(click) } label: {
                Icon(path: w.text("icon")).frame(width: 48, height: 48)
                    .foregroundStyle(primary ? theme.onAccent : theme.ink)
                    .background(primary ? theme.accent : theme.ink.opacity(0.07), in: Circle())
            }
            .buttonStyle(Press()).disabled(click == nil).opacity(click == nil ? 0.45 : 1).accessibilityLabel(w.text("label"))
        case "chips":
            ScrollView(.horizontal, showsIndicators: false) {
                HStack(spacing: 8) { ForEach(Array(w.nodes().enumerated()), id: \.offset) { chip($0.element) } }.padding(.horizontal, 20)
            }
            .padding(.horizontal, -20)
        case "stepper": stepper
        case "text_field": FieldView(w: w)
        case "item": item
        case "menu_item": menuItem
        case "switch":
            Toggle(isOn: Binding(get: { w.flag("checked") }, set: { if $0 != w.flag("checked") { Bridge.shared.click(w.id("toggle")) } })) {
                Text(w.text("label")).font(theme.type(16, .semibold))
            }
            .disabled(w.id("toggle") == nil)
            .padding(.horizontal, 16).frame(minHeight: 60).background(theme.surface, in: medium)
        case "checkbox": CheckLine(w: w)
        case "slider": SliderBox(w: w)
        case "select": SelectField(w: w)
        case "date_field": DateField(w: w)
        case "progress": ProgressBar(done: w.number("value"))
        case "reveal": Reveal(w: w)
        case "card": card
        default: EmptyView()
        }
    }

    private func items(_ children: [Node], gap: CGFloat? = nil) -> some View {
        ForEach(children.indices, id: \.self) { NodeView(w: children[$0], gap: gap) }
    }

    private var row: some View {
        let children = w.nodes()
        return HStack(spacing: 12) {
            ForEach(children.indices, id: \.self) { i in
                if children[i].fixed {
                    NodeView(w: children[i])
                } else {
                    NodeView(w: children[i], gap: gap ?? 2).frame(maxWidth: .infinity)
                }
            }
        }
    }

    private var label: some View {
        let name = w.text("style"), center = w.flag("center")
        let font: Font
        switch name {
        case "display": font = theme.type(150, .heavy)
        case "title": font = theme.type(28, .heavy)
        case "heading": font = theme.type(section ? 20 : 18, .bold)
        case "caption": font = theme.type(14)
        case "error": font = theme.type(15, .semibold)
        default: font = theme.type(16)
        }
        return Text(w.text("value")).font(font)
            .minimumScaleFactor(name == "display" ? 0.4 : 1).lineLimit(name == "display" ? 1 : nil)
            .opacity(name == "caption" ? 0.74 : 1)
            .foregroundStyle(name == "error" ? theme.error : ink)
            .multilineTextAlignment(center || !inScreen ? .center : .leading)
            .fixedSize(horizontal: false, vertical: name != "display")
            .frame(maxWidth: center || inScreen ? .infinity : nil, alignment: center ? .center : .leading)
            .accessibilityAddTraits(name == "heading" || name == "title" ? .isHeader : [])
    }

    private var bubble: some View {
        let mine = w.flag("mine"), at = w.number("at")
        return VStack(alignment: .trailing, spacing: 2) {
            let inside = w.nodes(), status = min(3, Int(w.number("status")))
            if !inside.isEmpty { VStack(spacing: 6) { items(inside) }.frame(width: 250).padding(.bottom, 4) }
            if !w.text("text").isEmpty { Text(w.text("text")).frame(alignment: .leading) }
            if at > 0 {
                HStack(spacing: 4) {
                    Text(clock(at)).opacity(0.78)
                    if status > 0 {
                        Text(status > 1 ? "✓✓" : "✓")
                            .foregroundStyle(status == 3 ? theme.read : (mine ? theme.onAccent : theme.ink))
                            .accessibilityLabel(["", "Envoyé", "Reçu", "Lu"][status])
                    }
                }
                .font(theme.type(12))
            }
        }
        .padding(EdgeInsets(top: 9, leading: 13, bottom: 7, trailing: 13))
        .foregroundStyle(mine ? theme.onAccent : theme.ink)
        .environment(\.cardInk, mine ? theme.onAccent : theme.ink)
        .background(
            mine ? theme.accent : theme.surface,
            in: UnevenRoundedRectangle(
                topLeadingRadius: 18, bottomLeadingRadius: mine ? 18 : 5, bottomTrailingRadius: mine ? 5 : 18, topTrailingRadius: 18
            )
        )
        .frame(maxWidth: 300, alignment: mine ? .trailing : .leading)
        .frame(maxWidth: .infinity, alignment: mine ? .trailing : .leading)
    }

    private var map: some View {
        let place = CLLocationCoordinate2D(latitude: w.number("latitude"), longitude: w.number("longitude"))
        let region = MKCoordinateRegion(center: place, latitudinalMeters: 900, longitudinalMeters: 900)
        return Map(initialPosition: .region(region), interactionModes: []) { Marker("", coordinate: place) }
            .frame(height: w.number("height")).clipShape(small)
            .overlay {
                Button { Bridge.shared.click(w.id("click")) } label: { Color.clear.contentShape(Rectangle()) }
                    .buttonStyle(.plain).accessibilityLabel("Ouvrir la carte")
            }
    }

    @ViewBuilder private var picture: some View {
        let size = w.number("size"), tint = w.text("background")
        let art = ArtView(art: w.node("art") ?? Node(fields: [:]))
            .padding(size == 0 ? 14 : tint.isEmpty ? 0 : 9)
        Group {
            if size > 0 { art.frame(width: size, height: size) } else { art.frame(maxWidth: .infinity).frame(height: w.number("height")) }
        }
        .background(tint.isEmpty ? Color.clear : Color(hex: tint), in: small)
    }

    private var button: some View {
        let click = w.id("click"), primary = w.flag("primary")
        return Button { Bridge.shared.click(click) } label: {
            Text(w.text("label")).font(theme.type(16, .bold)).multilineTextAlignment(.center)
                .padding(.horizontal, 14).padding(.vertical, 10)
                .frame(maxWidth: .infinity, minHeight: 54)
                .foregroundStyle(primary ? theme.onAccent : ink)
                .background { if primary { medium.fill(theme.accent) } else { medium.strokeBorder(ink.opacity(0.28), lineWidth: 1.5) } }
        }
        .buttonStyle(Press()).disabled(click == nil).opacity(click == nil ? 0.45 : 1)
    }

    private func chip(_ c: Node) -> some View {
        let selected = c.flag("selected")
        return Button { Bridge.shared.click(c.id("click")) } label: {
            Text(c.text("label")).font(theme.type(15, .semibold)).padding(.horizontal, 18).frame(height: 44)
                .foregroundStyle(selected ? theme.onAccent : theme.ink)
                .background(selected ? theme.accent : theme.surface, in: Capsule())
                .overlay { if !selected { Capsule().strokeBorder(theme.line) } }
        }
        .buttonStyle(Press()).accessibilityAddTraits(selected ? .isSelected : [])
    }

    private var stepper: some View {
        func side(_ path: String, _ name: String, _ id: Int?) -> some View {
            Button { Bridge.shared.click(id) } label: { Icon(path: path, size: 20).frame(width: 44, height: 44) }
                .buttonStyle(Press()).disabled(id == nil).opacity(id == nil ? 0.35 : 1).accessibilityLabel(name)
        }
        return HStack(spacing: 0) {
            side(lessPath, "Moins", w.id("less"))
            Text(w.text("value")).font(theme.type(16, .bold)).monospacedDigit().frame(minWidth: 22)
            side(morePath, "Plus", w.id("more"))
        }
        .background(theme.ink.opacity(0.07), in: Capsule()).fixedSize()
    }

    private var item: some View {
        let checked = w.flag("checked"), toggle = w.id("toggle"), click = w.id("click")
        return HStack(spacing: 0) {
            Button { Bridge.shared.click(toggle) } label: {
                CheckMark(checked: checked).padding(16)
            }
            .buttonStyle(Press()).disabled(toggle == nil)
            .accessibilityLabel(w.text("title")).accessibilityValue(checked ? "coché" : "non coché")
            Button { Bridge.shared.click(click) } label: {
                Text(w.text("title")).multilineTextAlignment(.leading).padding(.trailing, 12)
                    .frame(maxWidth: .infinity, minHeight: 58, alignment: .leading)
            }
            .buttonStyle(Press()).disabled(click == nil)
        }
        .background(theme.surface, in: medium)
    }

    private var menuItem: some View {
        Button { Bridge.shared.click(w.id("click")) } label: {
            HStack(spacing: 14) {
                Icon(path: w.text("icon"))
                Text(w.text("label")).font(theme.type(16, .semibold)).frame(maxWidth: .infinity, alignment: .leading)
                Text(w.text("detail")).foregroundStyle(theme.soft)
                Icon(path: nextPath).foregroundStyle(theme.soft)
            }
            .padding(.horizontal, 16).frame(minHeight: 60).background(theme.surface, in: medium)
        }
        .buttonStyle(Press()).disabled(w.id("click") == nil).accessibilityLabel(w.text("label"))
    }

    @ViewBuilder private var card: some View {
        let click = w.id("click"), primary = w.flag("primary")
        let body = VStack(alignment: .leading, spacing: 8) { items(w.nodes(), gap: primary ? 10 : nil) }
            .frame(maxWidth: .infinity, alignment: .leading)
            .padding(primary ? 20 : 12)
            .foregroundStyle(primary ? theme.onHero : theme.ink)
            .environment(\.cardInk, primary ? theme.onHero : nil)
            .background { if primary { theme.hero.clipShape(large) } else { large.fill(theme.surface).shadow(color: .black.opacity(0.06), radius: 8, y: 3) } }
        if let click {
            Button { Bridge.shared.click(click) } label: { body }.buttonStyle(Press())
        } else {
            body
        }
    }
}

struct FieldView: View {
    let w: Node
    @Environment(\.theme) private var theme
    @FocusState private var focused: Bool
    @State private var visible = false

    var body: some View {
        let label = w.text("label"), placeholder = w.text("placeholder"), password = w.flag("password")
        let value = Binding(get: { w.text("value") }, set: { if $0 != w.text("value") { Bridge.shared.input(w.id("input"), $0) } })
        let hint = Text(placeholder).foregroundStyle(theme.soft)
        let shape = RoundedRectangle(cornerRadius: theme.radius * 0.8)
        VStack(alignment: .leading, spacing: 7) {
            if !label.isEmpty { Text(label).font(theme.type(14, .semibold)).accessibilityHidden(true) }
            HStack(spacing: 10) {
                if !w.text("icon").isEmpty { Icon(path: w.text("icon"), size: 22).foregroundStyle(theme.soft) }
                Group {
                    if password && !visible {
                        SecureField("", text: value, prompt: hint)
                    } else if w.flag("multiline") {
                        TextField("", text: value, prompt: hint, axis: .vertical).lineLimit(4...12)
                    } else {
                        TextField("", text: value, prompt: hint)
                    }
                }
                .font(theme.type(17)).focused($focused)
                .textInputAutocapitalization(password ? .never : .sentences).autocorrectionDisabled(password)
                .submitLabel(w.id("submit") == nil ? .done : .send)
                .onSubmit {
                    guard let submit = w.id("submit") else { return }
                    Bridge.shared.click(submit)
                    // Dans une conversation, le clavier reste prêt pour la suite.
                    if label.isEmpty { focused = true }
                }
                .accessibilityLabel(label.isEmpty ? placeholder : label)
                if password {
                    Button(visible ? "Masquer" : "Afficher") { visible.toggle() }.font(theme.type(14, .bold)).foregroundStyle(theme.ink)
                }
            }
            .padding(.horizontal, 16).padding(.vertical, 14).frame(minHeight: 54)
            .background(theme.surface, in: shape)
            .overlay { shape.strokeBorder(focused ? theme.accent : theme.line, lineWidth: 1.5) }
            .contentShape(shape).onTapGesture { focused = true }
        }
    }
}

struct PhotoView: View {
    let name: String
    var whole = false
    @State private var image: UIImage?

    var body: some View {
        Color.clear
            .overlay { if let image { Image(uiImage: image).resizable().aspectRatio(contentMode: whole ? .fit : .fill) } }
            .task(id: name) {
                guard let source = Device.source(name) else { return }
                if source.isFileURL {
                    image = await Task.detached { UIImage(contentsOfFile: source.path) }.value
                } else if let data = try? await URLSession.shared.data(from: source).0 {
                    image = UIImage(data: data)
                }
            }
            .accessibilityElement().accessibilityLabel("Photo").accessibilityAddTraits(.isImage)
    }
}
