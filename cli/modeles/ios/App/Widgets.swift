import MapKit
import SwiftUI

/// Dessine un composant décrit par Rust.
struct NodeView: View {
    let w: Node
    var section = false
    var gap: CGFloat?
    /// Vrai pour une carte qui prend toute la hauteur de sa ligne.
    var fills = false
    @Environment(\.theme) private var theme
    @Environment(\.inScreen) private var inScreen
    @Environment(\.cardInk) private var cardInk
    @Environment(\.heading) private var heading
    @Environment(\.tight) private var tight
    @Environment(\.inPanel) private var inPanel
    @Environment(\.side) private var side

    private var ink: Color { cardInk ?? theme.ink }

    /// L'arrondi des images.
    private var corner: CGFloat { tight ? 0 : theme.outline ? theme.radius : theme.radius * 0.72 }
    private var pill: AnyShape { theme.pill ? AnyShape(Capsule()) : AnyShape(medium) }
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
                // Sous une photo ronde, dans une carte, le nom reprend sa taille.
                .environment(\.heading, heading == 135 ? 0 : heading)
        case "row": row
        case "wrap":
            let children = w.nodes()
            Flow { ForEach(children.indices, id: \.self) { NodeView(w: children[$0]) } }
        case "banner": Banner(w: w)
        case "people": People(w: w)
        case "calendar": MonthBox(w: w)
        case "curve": Curve(w: w)
        case "strip": Strip(w: w, side: side)
        case "search_bar": SearchBar(w: w)
        case "pin_map": PinMap(w: w).clipShape(small)
        case "list":
            VStack(spacing: 10) { items(w.nodes()) }
        case "grid":
            GridBox(w: w)
        case "divider":
            theme.line.frame(height: 1)
        case "loading":
            Waiting(seen: w.id("seen"))
        case "text": Words(w: w, section: section)
        case "pair":
            let strong = w.flag("strong")
            HStack(spacing: 16) {
                Text(w.text("label")).opacity(strong ? 1 : 0.78).frame(maxWidth: .infinity, alignment: .leading)
                Text(w.text("value"))
            }
            .font(theme.style(strong ? "strong" : "body"))
        case "tag":
            let tint = w.has("tint") ? UIColor(Color(hex: w.text("tint"))) : nil
            HStack(spacing: 5) {
                if !w.text("icon").isEmpty { Icon(path: w.text("icon"), size: 14) }
                Text(w.text("label")).font(theme.type(tint == nil ? 13 : 12, .semibold)).lineLimit(1)
            }
            .foregroundStyle(tint.map { Color($0) } ?? ink).padding(.horizontal, 11).padding(.vertical, 5)
            .background(tint.map { Color($0).opacity(0.1) } ?? theme.accent.opacity(0.13), in: Capsule())
            .overlay { if let tint { Capsule().strokeBorder(Color(tint).opacity(0.4)) } }
            .fixedSize()
            .contentShape(Capsule())
            .onTapGesture { if let click = w.id("click") { Bridge.shared.click(click) } }
            .allowsHitTesting(w.id("click") != nil)
            .accessibilityAddTraits(w.id("click") != nil ? .isButton : [])
        case "avatar":
            let little = w.flag("small")
            Text(w.text("label")).font(theme.type(little ? 15 : 23, .heavy)).foregroundStyle(theme.onAccent)
                .frame(width: little ? 40 : 64, height: little ? 40 : 64).background(theme.accent, in: Circle()).accessibilityHidden(true)
        case "time":
            Text(clock(w.number("at"))).font(theme.type(13)).opacity(0.7).fixedSize()
        case "bubble": bubble
        case "picture": picture
        case "photo": PhotoBox(w: w, radius: corner)
        case "audio": AudioView(src: w.text("src"), seconds: w.number("seconds"))
        case "video" where w.flag("quiet"): QuietVideo(w: w, radius: corner)
        case "video": VideoBox(src: w.text("src")).frame(height: w.number("height")).clipShape(small)
        case "map": map
        case "button": button
        case "icon_button": IconButtonBox(w: w)
        case "chips": Chips(w: w, side: side)
        case "stepper": stepper
        case "text_field": FieldView(w: w)
        case "item": item
        case "menu_item": menuItem
        case "switch":
            Toggle(isOn: Binding(get: { w.flag("checked") }, set: { if $0 != w.flag("checked") { Bridge.shared.click(w.id("toggle")) } })) {
                Text(w.text("label")).font(theme.type(16, .semibold))
            }
            .disabled(w.id("toggle") == nil).tint(theme.fill)
            .padding(.horizontal, 16).frame(minHeight: 60).background(theme.surface, in: medium)
            .overlay { if theme.outline { medium.strokeBorder(theme.line) } }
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
        let children = w.nodes(), top = w.flag("top")
        return HStack(alignment: top ? .top : .center, spacing: theme.compact ? 10 : 12) {
            ForEach(children.indices, id: \.self) { i in
                if children[i].fixed {
                    NodeView(w: children[i])
                } else {
                    NodeView(w: children[i], gap: gap ?? 2).frame(minWidth: 0, maxWidth: .infinity)
                }
            }
        }
        .environment(\.heading, top ? 150 : heading)
    }

    private var bubble: some View {
        let mine = w.flag("mine"), at = w.number("at"), sender = w.text("sender"), quote = w.text("quote"), faded = w.flag("faded")
        let ink = mine ? theme.onFill : theme.ink, mark = mine ? ink : theme.accent
        let shape = UnevenRoundedRectangle(
            topLeadingRadius: 18, bottomLeadingRadius: mine ? 18 : 5, bottomTrailingRadius: mine ? 5 : 18, topTrailingRadius: 18
        )
        let inside = w.nodes(), status = min(3, Int(w.number("status")))
        let words = VStack(alignment: .leading, spacing: 2) {
            if !sender.isEmpty, !w.flag("sender_hidden") { Text(sender).font(theme.type(12, .bold)).foregroundStyle(theme.accent).lineLimit(1) }
            if !quote.isEmpty {
                VStack(alignment: .leading, spacing: 0) {
                    Text(w.text("quote_name")).font(theme.type(11.5, .bold)).foregroundStyle(mark).lineLimit(1)
                    Text(quote).font(theme.type(12.5)).opacity(0.8).lineLimit(2)
                }
                .padding(.leading, 12).padding(.trailing, 9).padding(.vertical, 5)
                .background(ink.opacity(0.1)).overlay(alignment: .leading) { mark.frame(width: 3) }
                .clipShape(RoundedRectangle(cornerRadius: 9)).padding(.bottom, 4)
            }
            if !inside.isEmpty { VStack(spacing: 6) { items(inside) }.frame(width: 250).padding(.bottom, 4) }
            if !w.text("text").isEmpty { Text(w.text("text")).italic(faded).opacity(faded ? 0.65 : 1) }
        }
        let body = VStack(alignment: .trailing, spacing: 2) {
            words
            if at > 0 {
                HStack(spacing: 4) {
                    Text((w.has("note") ? w.text("note") + " · " : "") + clock(at)).opacity(0.78)
                    if status > 0 {
                        Text(status > 1 ? "✓✓" : "✓").foregroundStyle(status == 3 ? theme.read : ink)
                            .accessibilityLabel(["", say("Sent", "Envoyé"), say("Received", "Reçu"), say("Read", "Lu")][status])
                    }
                }
                .font(theme.type(12))
            }
        }
        .padding(EdgeInsets(top: 9, leading: 13, bottom: 7, trailing: 13))
        .foregroundStyle(ink).environment(\.cardInk, ink)
        .background(mine ? theme.fill : theme.surface, in: shape)
        .overlay { if w.flag("highlight") { shape.strokeBorder(mine ? theme.ink : theme.accent, lineWidth: 2) } }
        .contentShape(shape)
        return HStack(alignment: .bottom, spacing: 6) {
            if w.has("sender") {
                // La photo se montre à côté du dernier message d'affilée.
                if w.flag("sender_last") { Face(photo: w.text("sender_photo"), name: sender, size: 28) } else { Color.clear.frame(width: 28, height: 1) }
            }
            Group {
                if let long = w.id("long") {
                    body.onLongPressGesture(minimumDuration: 0.4) {
                        UIImpactFeedbackGenerator(style: .medium).impactOccurred()
                        Bridge.shared.click(long)
                    }
                    .accessibilityAction(named: "Options") { Bridge.shared.click(long) }
                } else {
                    body
                }
            }
            .frame(maxWidth: 300, alignment: mine ? .trailing : .leading)
            .frame(maxWidth: .infinity, alignment: mine ? .trailing : .leading)
        }
    }

    private var map: some View {
        let place = CLLocationCoordinate2D(latitude: w.number("latitude"), longitude: w.number("longitude"))
        let region = MKCoordinateRegion(center: place, latitudinalMeters: 900, longitudinalMeters: 900)
        return Map(initialPosition: .region(region), interactionModes: []) { Marker("", coordinate: place) }
            .frame(height: w.number("height")).clipShape(small)
            .overlay {
                Button { Bridge.shared.click(w.id("click")) } label: { Color.clear.contentShape(Rectangle()) }
                    .buttonStyle(.plain).accessibilityLabel(say("Open the map", "Ouvrir la carte"))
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
        .overlay {
            if !w.text("stamp").isEmpty {
                let side = (size > 0 ? size : w.number("height")) * 0.2
                PhotoView(name: w.text("stamp"), whole: true).frame(width: side, height: side).padding(4).background(.white, in: RoundedRectangle(cornerRadius: 12))
            }
        }
    }

    @ViewBuilder private var button: some View {
        if w.flag("small") || w.flag("plain") || w.flag("solid") { SmallButton(w: w) } else { wide }
    }

    private var wide: some View {
        let click = w.id("click"), primary = w.flag("primary")
        return Button { Bridge.shared.click(click) } label: {
            HStack(spacing: 8) {
                if !w.text("icon").isEmpty { Icon(path: w.text("icon"), size: 18) }
                Text(w.text("label")).font(theme.style("button")).multilineTextAlignment(.center)
            }
            .padding(.horizontal, 14).padding(.vertical, 10)
            .frame(maxWidth: .infinity, minHeight: 54)
            .foregroundStyle(primary ? theme.onFill : ink)
            .background { if primary { pill.fill(theme.fill) } }
            .overlay { if !primary { pill.stroke(ink.opacity(0.28), lineWidth: 1.5).padding(0.75) } }
        }
        .buttonStyle(Press()).disabled(click == nil).opacity(click == nil ? 0.45 : 1)
    }

    private var stepper: some View {
        func side(_ path: String, _ name: String, _ id: Int?) -> some View {
            Button { Bridge.shared.click(id) } label: { Icon(path: path, size: 20).frame(width: 44, height: 44) }
                .buttonStyle(Press()).disabled(id == nil).opacity(id == nil ? 0.35 : 1).accessibilityLabel(name)
        }
        return HStack(spacing: 0) {
            side(lessPath, say("Less", "Moins"), w.id("less"))
            Text(w.text("value")).font(theme.type(16, .bold)).monospacedDigit().frame(minWidth: 22)
            side(morePath, say("More", "Plus"), w.id("more"))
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
            .accessibilityLabel(w.text("title")).accessibilityValue(checked ? say("ticked", "coché") : say("not ticked", "non coché"))
            Button { Bridge.shared.click(click) } label: {
                Text(w.text("title")).multilineTextAlignment(.leading).padding(.trailing, 12)
                    .frame(maxWidth: .infinity, minHeight: 58, alignment: .leading)
            }
            .buttonStyle(Press()).disabled(click == nil)
        }
        .background(theme.surface, in: medium)
    }

    private var menuItem: some View {
        let framed = theme.outline && !inPanel
        return Button { Bridge.shared.click(w.id("click")) } label: {
            HStack(spacing: 14) {
                if framed {
                    Icon(path: w.text("icon"), size: 19).foregroundStyle(theme.accent).frame(width: 38, height: 38).background(theme.tinted(), in: Circle())
                } else {
                    Icon(path: w.text("icon"))
                }
                Text(w.text("label")).font(theme.style("label")).multilineTextAlignment(.leading).frame(maxWidth: .infinity, alignment: .leading)
                Text(w.text("detail")).foregroundStyle(theme.soft)
                Icon(path: nextPath).foregroundStyle(theme.soft)
            }
            .padding(.horizontal, framed ? 14 : 16).frame(minHeight: 60).background(theme.surface, in: medium)
            .overlay { if framed { medium.strokeBorder(theme.line) } }
        }
        .buttonStyle(Press()).disabled(w.id("click") == nil).accessibilityLabel(w.text("label"))
    }

    @ViewBuilder private var card: some View {
        let click = w.id("click"), children = w.nodes()
        if let click, children.contains(where: \.touchable) {
            // Les boutons à l'intérieur gardent leur propre geste.
            cardBody(children).contentShape(Rectangle()).onTapGesture { Bridge.shared.click(click) }
        } else if let click {
            Button { Bridge.shared.click(click) } label: { cardBody(children) }.buttonStyle(Press())
        } else {
            cardBody(children)
        }
    }

    private func cardBody(_ children: [Node]) -> some View {
        let primary = w.flag("primary"), flat = w.flag("flat"), flush = w.flag("flush"), chosen = w.flag("chosen")
        // Une carte qui commence par une image n'a pas de cadre : l'image suffit.
        let image = children.first.map { ["photo", "video"].contains($0.type) && !$0.flag("round") } ?? false
        let poster = theme.outline && !primary && !flush && image, bare = flat || poster
        let words: Color? = primary ? theme.onHero : bare ? cardInk : nil
        let border: Color? = chosen ? theme.accent : theme.outline && !bare && !primary ? theme.line : nil
        return VStack(alignment: .leading, spacing: flat ? 9 : poster ? 3 : theme.compact ? 6 : 8) {
            ForEach(children.indices, id: \.self) { i in
                let edge = !flush || ["photo", "video", "strip"].contains(children[i].type)
                NodeView(w: children[i], gap: primary ? 10 : nil).padding(.horizontal, edge ? 0 : 14).padding(.vertical, edge ? 0 : 6)
            }
        }
        .environment(\.heading, flat || flush ? 160 : primary ? 0 : 135).environment(\.side, 0)
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(bare || flush ? 0 : primary ? 20 : 12)
        .frame(maxHeight: fills ? .infinity : nil, alignment: .top)
        .foregroundStyle(words ?? theme.ink).environment(\.cardInk, words)
        .background {
            if primary {
                theme.hero.clipShape(large)
            } else if !bare {
                large.fill(chosen ? theme.tinted(0.1) : theme.surface).shadow(color: .black.opacity(theme.outline ? 0 : 0.06), radius: 8, y: 3)
            }
        }
        .overlay { if let border { large.strokeBorder(border) } }
        .clipShape(AnyShape(flush ? AnyShape(large) : AnyShape(Rectangle().inset(by: -20))))
    }
}

/// Une grille. Des cartes de texte côte à côte ont la même hauteur.
struct GridBox: View {
    let w: Node

    var body: some View {
        let children = w.nodes(), count = w.has("columns") ? max(1, Int(w.number("columns"))) : 2, tight = w.flag("tight"), space: CGFloat = tight ? 2 : 14
        VStack(spacing: space) {
            ForEach(Array(stride(from: 0, to: children.count, by: count)), id: \.self) { start in
                let line = Array(children[start..<min(start + count, children.count)])
                let even = line.allSatisfy { $0.type == "card" && $0.nodes().allSatisfy { $0.type == "text" } }
                HStack(alignment: .top, spacing: space) {
                    ForEach(line.indices, id: \.self) { NodeView(w: line[$0], fills: even).frame(minWidth: 0, maxWidth: .infinity) }
                    ForEach(0..<(count - line.count), id: \.self) { _ in Color.clear.frame(maxWidth: .infinity).frame(height: 1) }
                }
                .fixedSize(horizontal: false, vertical: true)
            }
        }
        .environment(\.tight, tight)
    }
}

/// L'attente en bas d'une liste : apparaître suffit à demander la suite.
struct Waiting: View {
    let seen: Int?
    @State private var asked = false

    var body: some View {
        ProgressView().controlSize(.large).frame(maxWidth: .infinity).padding(14).accessibilityLabel(say("Loading", "Chargement"))
            .modifier(Seen(part: 0.1) { now in
                guard now, !asked, let seen else { return }
                asked = true
                DispatchQueue.main.async { Bridge.shared.click(seen) }
            })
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
                    Button(visible ? say("Hide", "Masquer") : say("Show", "Afficher")) { visible.toggle() }.font(theme.type(14, .bold)).foregroundStyle(theme.ink)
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
    @State private var shown = ""
    private static let kept: NSCache<NSString, UIImage> = {
        let cache = NSCache<NSString, UIImage>()
        cache.totalCostLimit = 120_000_000
        return cache
    }()

    var body: some View {
        let ready = shown == name ? image : Self.kept.object(forKey: name as NSString)
        Color.clear
            .overlay { if let ready { Image(uiImage: ready).resizable().aspectRatio(contentMode: whole ? .fit : .fill) } }
            .task(id: name) {
                if let known = Self.kept.object(forKey: name as NSString) { return keep(known) }
                guard let source = Device.source(name) else { return }
                var data: Data?
                if source.isFileURL { data = try? Data(contentsOf: source) } else { data = try? await URLSession.shared.data(from: source).0 }
                guard let data, let new = await UIImage(data: data)?.byPreparingForDisplay(), !Task.isCancelled else { return }
                Self.kept.setObject(new, forKey: name as NSString, cost: Int(new.size.width * new.size.height * 4))
                keep(new)
            }
            .accessibilityElement().accessibilityLabel("Photo").accessibilityAddTraits(.isImage)
    }

    private func keep(_ new: UIImage) {
        image = new
        shown = name
    }
}
