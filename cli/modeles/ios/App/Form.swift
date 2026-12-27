import SwiftUI

/// L'arrivée d'un composant à l'écran.
struct Entering: ViewModifier {
    let name: String
    @State private var shown = false
    @Environment(\.accessibilityReduceMotion) private var calm

    func body(content: Content) -> some View {
        content
            .opacity(shown ? 1 : 0)
            .offset(y: shown || name != "rise" || calm ? 0 : 14)
            .scaleEffect(shown || name != "zoom" || calm ? 1 : 0.92)
            .onAppear { withAnimation(.easeOut(duration: 0.3)) { shown = true } }
    }
}

struct CheckLine: View {
    let w: Node
    @Environment(\.theme) private var theme

    var body: some View {
        let checked = w.flag("checked"), toggle = w.id("toggle")
        Button { Bridge.shared.click(toggle) } label: {
            HStack(spacing: 14) {
                CheckMark(checked: checked)
                Text(w.text("label")).font(theme.type(16, .semibold)).multilineTextAlignment(.leading)
                    .frame(maxWidth: .infinity, alignment: .leading)
            }
            .padding(.horizontal, 16).padding(.vertical, 10).frame(minHeight: 60)
            .background(theme.surface, in: RoundedRectangle(cornerRadius: theme.radius * 0.8))
        }
        .buttonStyle(Press()).disabled(toggle == nil)
        .accessibilityLabel(w.text("label")).accessibilityValue(checked ? say("ticked", "coché") : say("not ticked", "non coché"))
    }
}

struct CheckMark: View {
    let checked: Bool
    @Environment(\.theme) private var theme

    var body: some View {
        RoundedRectangle(cornerRadius: 8).fill(checked ? theme.accent : .clear)
            .overlay { RoundedRectangle(cornerRadius: 8).strokeBorder(checked ? theme.accent : theme.soft, lineWidth: 2) }
            .overlay { if checked { Image(systemName: "checkmark").font(.system(size: 14, weight: .heavy)).foregroundStyle(theme.onAccent) } }
            .frame(width: 26, height: 26)
    }
}

struct SliderBox: View {
    let w: Node
    @Environment(\.theme) private var theme

    var body: some View {
        let change = w.id("change"), low = w.number("min"), high = w.number("max"), step = w.number("step")
        let value = Binding(get: { w.number("value") }, set: { raw in
            // La valeur la plus proche permise par le pas.
            let next = min(max(low + ((raw - low) / step).rounded() * step, low), high)
            if next != w.number("value") { Bridge.shared.input(change, String(next)) }
        })
        VStack(spacing: 4) {
            HStack(spacing: 16) {
                Text(w.text("label")).font(theme.type(16, .semibold)).frame(maxWidth: .infinity, alignment: .leading)
                Text(w.text("detail")).font(theme.type(16, .bold)).monospacedDigit()
            }
            .accessibilityHidden(true)
            Slider(value: value, in: low...high).disabled(change == nil)
                .accessibilityLabel(w.text("label")).accessibilityValue(w.text("detail"))
        }
        .padding(EdgeInsets(top: 14, leading: 16, bottom: 10, trailing: 16))
        .background(theme.surface, in: RoundedRectangle(cornerRadius: theme.radius * 0.8))
    }
}

/// L'apparence des champs qui ouvrent un choix.
private struct PickerLine: View {
    let value: String
    let placeholder: String
    let symbol: String
    @Environment(\.theme) private var theme

    var body: some View {
        let shape = RoundedRectangle(cornerRadius: theme.radius * 0.8)
        HStack(spacing: 10) {
            Text(value.isEmpty ? placeholder : value).font(theme.type(17))
                .foregroundStyle(value.isEmpty ? theme.soft : theme.ink)
                .multilineTextAlignment(.leading).frame(maxWidth: .infinity, alignment: .leading)
            Image(systemName: symbol).foregroundStyle(theme.soft)
        }
        .padding(.horizontal, 16).padding(.vertical, 14).frame(minHeight: 54)
        .background(theme.surface, in: shape)
        .overlay { shape.strokeBorder(theme.line, lineWidth: 1.5) }
        .contentShape(shape)
    }
}

struct SelectField: View {
    let w: Node
    @Environment(\.theme) private var theme

    var body: some View {
        let options = w.fields["options"] as? [String] ?? [], select = w.id("select"), selected = w.id("selected")
        VStack(alignment: .leading, spacing: 7) {
            if !w.text("label").isEmpty { Text(w.text("label")).font(theme.type(14, .semibold)).accessibilityHidden(true) }
            Menu {
                ForEach(options.indices, id: \.self) { i in
                    Button { Bridge.shared.input(select, String(i)) } label: {
                        if i == selected { Label(options[i], systemImage: "checkmark") } else { Text(options[i]) }
                    }
                }
            } label: {
                PickerLine(value: w.text("value"), placeholder: hint(w.text("placeholder")), symbol: "chevron.up.chevron.down")
            }
            .disabled(select == nil)
            .accessibilityLabel(w.text("label").isEmpty ? hint(w.text("placeholder")) : w.text("label")).accessibilityValue(w.text("value"))
        }
    }
}

struct DateField: View {
    let w: Node
    @Environment(\.theme) private var theme
    @State private var open = false
    @State private var picked = Date()

    /// Le format échangé avec Rust, le même dans tous les pays.
    private var format: DateFormatter {
        let format = DateFormatter()
        format.locale = Locale(identifier: "en_US_POSIX")
        format.calendar = Calendar(identifier: .gregorian)
        format.dateFormat = w.flag("clock") ? "HH:mm" : "yyyy-MM-dd"
        return format
    }

    var body: some View {
        let clock = w.flag("clock"), input = w.id("input"), date = format.date(from: w.text("value"))
        let shown = date.map { clock ? $0.formatted(date: .omitted, time: .shortened) : $0.formatted(date: .abbreviated, time: .omitted) }
        VStack(alignment: .leading, spacing: 7) {
            if !w.text("label").isEmpty { Text(w.text("label")).font(theme.type(14, .semibold)).accessibilityHidden(true) }
            Button {
                picked = date ?? Date()
                open = true
            } label: {
                PickerLine(value: shown ?? w.text("value"), placeholder: hint(w.text("placeholder")), symbol: clock ? "clock" : "calendar")
            }
            .buttonStyle(Press()).disabled(input == nil)
            .accessibilityLabel(w.text("label").isEmpty ? hint(w.text("placeholder")) : w.text("label"))
            .accessibilityValue(shown ?? w.text("value"))
        }
        .sheet(isPresented: $open) {
            VStack(spacing: 12) {
                if clock {
                    DatePicker("", selection: $picked, displayedComponents: .hourAndMinute).datePickerStyle(.wheel).labelsHidden()
                } else {
                    DatePicker("", selection: $picked, displayedComponents: .date).datePickerStyle(.graphical).labelsHidden()
                }
                Button {
                    Bridge.shared.input(input, format.string(from: picked))
                    open = false
                } label: {
                    Text(say("Done", "Valider")).font(theme.type(16, .bold)).frame(maxWidth: .infinity, minHeight: 54)
                        .foregroundStyle(theme.onAccent).background(theme.accent, in: RoundedRectangle(cornerRadius: theme.radius * 0.8))
                }
                .buttonStyle(Press())
            }
            .padding(20).tint(theme.accent)
            .presentationDetents([.height(clock ? 330 : 470)]).presentationDragIndicator(.visible)
        }
    }
}

struct ProgressBar: View {
    let done: Double
    @Environment(\.theme) private var theme

    var body: some View {
        GeometryReader { space in
            Capsule().fill(theme.ink.opacity(0.12))
                .overlay(alignment: .leading) { Capsule().fill(theme.accent).frame(width: space.size.width * done) }
        }
        .frame(height: 8).clipShape(Capsule()).animation(.easeOut(duration: 0.35), value: done)
        .accessibilityElement().accessibilityLabel(say("Progress", "Avancement")).accessibilityValue("\(Int((done * 100).rounded())) %")
    }
}

/// Contenu qui s'ouvre et se referme en douceur.
struct Reveal: View {
    let w: Node

    var body: some View {
        let visible = w.flag("visible"), children = w.nodes()
        VStack(spacing: 16) {
            if visible {
                ForEach(children.indices, id: \.self) { NodeView(w: children[$0]) }.transition(.opacity)
            }
        }
        .frame(maxWidth: .infinity).clipped().animation(.easeOut(duration: 0.26), value: visible)
    }
}
