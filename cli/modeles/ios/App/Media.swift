import AVKit
import SwiftUI

/// Un seul son à la fois, comme dans toutes les messageries.
@MainActor
final class Sound: ObservableObject {
    static let shared = Sound()
    @Published private(set) var src = ""
    @Published private(set) var playing = false
    @Published private(set) var position = 0.0
    @Published private(set) var duration = 0.0
    private let player = AVPlayer()

    private init() {
        player.addPeriodicTimeObserver(forInterval: CMTime(value: 1, timescale: 10), queue: .main) { [weak self] time in
            MainActor.assumeIsolated {
                guard let self, self.playing else { return }
                self.position = time.seconds
                if let total = self.player.currentItem?.duration.seconds, total.isFinite { self.duration = total }
            }
        }
        NotificationCenter.default.addObserver(forName: AVPlayerItem.didPlayToEndTimeNotification, object: nil, queue: .main) { [weak self] _ in
            MainActor.assumeIsolated {
                guard let self, self.playing else { return }
                self.playing = false
                self.position = 0
                self.player.seek(to: .zero)
            }
        }
    }

    func toggle(_ target: String) {
        if src == target {
            if playing { player.pause() } else { player.play() }
            playing.toggle()
            return
        }
        guard let url = Device.source(target) else { return }
        // Audible même quand l'iPhone est en silencieux.
        try? AVAudioSession.sharedInstance().setCategory(.playback)
        src = target
        position = 0
        duration = 0
        player.replaceCurrentItem(with: AVPlayerItem(url: url))
        player.play()
        playing = true
    }

    func seek(_ part: Double) {
        position = part * duration
        player.seek(to: CMTime(seconds: position, preferredTimescale: 600))
    }
}

struct AudioView: View {
    let src: String, seconds: Double
    @ObservedObject private var sound = Sound.shared
    @Environment(\.cardInk) private var ink
    @Environment(\.theme) private var theme

    var body: some View {
        let mine = sound.src == src, playing = mine && sound.playing
        let total = mine && sound.duration > 0 ? sound.duration : seconds
        let shown = Int(mine && sound.position > 0 ? sound.position : total)
        let part = mine && total > 0 ? min(1, sound.position / total) : 0
        let color = ink ?? theme.ink
        HStack(spacing: 10) {
            Button { sound.toggle(src) } label: {
                Image(systemName: playing ? "pause.fill" : "play.fill").font(.system(size: 18))
                    .frame(width: 42, height: 42).background(color.opacity(0.16), in: Circle())
            }
            .buttonStyle(Press()).accessibilityLabel(playing ? "Pause" : say("Play", "Écouter"))
            GeometryReader { area in
                ZStack(alignment: .leading) {
                    Capsule().fill(color.opacity(0.25)).frame(height: 4)
                    Capsule().fill(color).frame(width: max(4, area.size.width * part), height: 4)
                    Circle().fill(color).frame(width: 13, height: 13).offset(x: (area.size.width - 13) * part)
                }
                .frame(maxHeight: .infinity).contentShape(Rectangle())
                .gesture(DragGesture(minimumDistance: 0).onChanged { drag in
                    if mine { sound.seek(max(0, min(1, drag.location.x / area.size.width))) }
                })
            }
            .frame(height: 32)
            Text(String(format: "%d:%02d", shown / 60, shown % 60)).font(theme.type(13)).monospacedDigit()
        }
        .foregroundStyle(color).padding(4)
    }
}

struct VideoBox: View {
    let src: String
    @State private var player: AVPlayer?

    var body: some View {
        VideoPlayer(player: player).background(.black)
            .task(id: src) { player = Device.source(src).map { AVPlayer(url: $0) } }
            .onDisappear { player?.pause() }
            .accessibilityLabel(say("Video", "Vidéo"))
    }
}
