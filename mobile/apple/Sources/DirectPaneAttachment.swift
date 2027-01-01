// ABOUTME: Connects a Ghostty surface to one input-fenced SSH terminal attachment.
// ABOUTME: Closes the channel when the selection leaves and preserves failures for explicit retry.
import SwiftUI

@MainActor
final class DirectPaneAttachment: ObservableObject, Identifiable {
    let id = UUID()
    let target: InputTarget
    let agent: String?
    private let channel: MobilePty?
    private let session: MobileSession
    private var images: TerminalImages?
    private(set) var surface: GhosttyPaneSurface?
    private var startup = HerdrAttachStartup()
    /// Ghostty's latest grid, once it has laid out.
    private(set) var grid: Viewport?
    private var closed = false
    @Published private(set) var cachedViewport: String?
    var hasPaneOutput: Bool { startup.hasPaneOutput }
    @Published private(set) var inputWarning: String?
    @Published private(set) var failure: String?

    init(session: MobileSession, target: InputTarget, size: Viewport, agent: String?, cachedViewport: String?,
         resized: @escaping @MainActor () -> Void) {
        self.session = session
        self.target = target
        self.agent = agent
        self.cachedViewport = cachedViewport
        do {
            let pty = try session.attachTerminal(target: target, cols: size.columns, rows: size.rows,
                                                 cellWidth: size.cellWidth, cellHeight: size.cellHeight)
            channel = pty
            let stored = UserDefaults.standard.object(forKey: TerminalPreferences.textSize) as? Int
            surface = GhosttyPaneSurface(write: { [weak self] data in
                do { try pty.write(bytes: data); return true }
                catch {
                    Task { @MainActor in self?.warnInput(error) }
                    return false
                }
            }, resize: { [weak self] viewport in
                try? pty.resize(cols: viewport.columns, rows: viewport.rows,
                                cellWidth: viewport.cellWidth, cellHeight: viewport.cellHeight)
                self?.grid = viewport
                resized()
            }, textSize: stored)
            images = TerminalImages(load: { session.terminalImage(serial: $0) }, changed: { [weak self] placements, pictures in
                self?.surface?.show(placements, pictures: pictures)
            })
        } catch {
            channel = nil
            surface = nil
            failure = Self.describe(error)
        }
    }

    func readOutput() async {
        guard let channel, surface != nil, failure == nil, !closed else { return }
        let reader = Task.detached(priority: .userInitiated) { [weak self] in
            do {
                while !Task.isCancelled {
                    let bytes = try channel.readWaiting()
                    guard !Task.isCancelled else { return }
                    if !bytes.isEmpty { await self?.display(bytes) }
                }
            } catch {
                if !Task.isCancelled { await self?.finish(error) }
            }
        }
        await withTaskCancellationHandler {
            await reader.value
        } onCancel: { reader.cancel() }
    }

    /// Follows image positions on their own thread, so they move with the text.
    func readImages() async {
        guard images != nil, failure == nil, !closed else { return }
        let session = session, pane = target.paneId
        let reader = Task.detached(priority: .userInitiated) { [weak self] in
            var version: UInt64 = 0
            while !Task.isCancelled {
                guard let scene = session.waitTerminalImages(pane: pane, after: version) else {
                    if await self?.closed != false { return }
                    continue
                }
                version = scene.version
                guard !Task.isCancelled else { return }
                await self?.receive(scene)
            }
        }
        await withTaskCancellationHandler {
            await reader.value
        } onCancel: { reader.cancel() }
    }

    private func receive(_ scene: MobileImageScene) {
        guard !closed else { return }
        images?.receive(scene.placements)
    }

    private func display(_ bytes: Data) {
        guard !closed else { return }
        let awaitingScreen = cachedViewport != nil && !hasPaneOutput
        let output = startup.receive(bytes)
        guard !output.isEmpty else { return }
        if awaitingScreen, hasPaneOutput {
            surface?.receive(output) { [weak self] in self?.dismissCachedViewport() }
        } else {
            surface?.receive(output)
        }
    }

    func dismissCachedViewport() {
        if cachedViewport != nil { cachedViewport = nil }
    }

    private func finish(_ error: Error) {
        guard !closed else { return }
        let tail = startup.finish()
        if !tail.isEmpty { surface?.receive(tail) }
        failure = Self.describe(error)
        close()
    }

    func send(_ input: MobileConnection.Input) -> Bool {
        guard failure == nil, let surface else { return false }
        switch input {
        case let .key(key, flags): return surface.sendKey(key, modifiers: flags)
        case let .paste(text, pressReturn): return surface.paste(text, pressReturn: pressReturn)
        case .text: return false  // Ghostty handles native typing directly.
        }
    }

    private static func describe(_ error: Error) -> String {
        switch error as? MobileError {
        case .StaleView: return "The selected pane changed."
        case .TerminalUnavailable: return "The SSH host couldn’t start Herdr direct attach."
        case .TerminalLookup: return "Herdr couldn’t find the selected terminal in this session."
        case .TerminalTimeout: return "The SSH host didn’t answer the attach request."
        case .TerminalEnded: return "Herdr closed this terminal attachment."
        case .TerminalStarting: return "The terminal is still opening. Type again when it appears."
        case .TerminalQueueFull: return "The terminal input queue is full. Try again."
        default: return error.localizedDescription
        }
    }

    private func warnInput(_ error: Error) {
        guard !closed else { return }
        inputWarning = Self.describe(error)
    }

    func clearWarning() { inputWarning = nil }

    func close() {
        closed = true
        images?.stop()
        channel?.close()
    }
}

struct DirectPaneDisplay: View {
    @EnvironmentObject private var appearance: WindowTerminalAppearance
    @ObservedObject var pane: DirectPaneAttachment
    @Binding var keyboard: Bool
    @Binding var modifiers: UInt8
    let pointSize: CGFloat
    let retry: () -> Void
    let openAgents: () -> Void
    var browserDrag: ((CGFloat) -> Void)?
    var covered = false

    var body: some View {
        Group {
            if let failure = pane.failure {
                ContentUnavailableView {
                    Label("Couldn’t attach to this terminal", systemImage: "terminal")
                } description: {
                    Text(failure)
                } actions: {
                    Button("Try Again", action: retry)
                }
            } else if let surface = pane.surface {
                GhosttyPaneView(surface: surface, keyboard: $keyboard, modifiers: $modifiers,
                               openAgents: openAgents, browserDrag: browserDrag, covered: covered)
                    .overlay {
                        if let screen = pane.cachedViewport { CachedPaneViewport(text: screen, pointSize: pointSize) }
                    }
                    .onReceive(surface.$reportedAppearance) { mode in
                        if appearance.reported != mode { appearance.reported = mode }
                    }
            }
        }
        .overlay(alignment: .bottom) {
            if let warning = pane.inputWarning, pane.failure == nil {
                Text(warning).font(.footnote).padding(8).background(.regularMaterial, in: Capsule())
                    .task(id: warning) {
                        do { try await Task.sleep(for: .seconds(3)) } catch { return }
                        pane.clearWarning()
                    }
            }
        }
        .task(id: pane.id) { await pane.readOutput() }
        .task(id: pane.id) { await pane.readImages() }
    }
}

struct CachedPaneViewport: View {
    let text: String
    let pointSize: CGFloat

    var body: some View {
        Text(verbatim: text)
            .font(.system(size: pointSize, design: .monospaced))
            .fixedSize()
            .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
            .clipped()
            .background(TerminalDisplay.background)
            .overlay(alignment: .topTrailing) {
                Label("Last screen", systemImage: "clock")
                    .font(.caption2).padding(5).background(.regularMaterial, in: Capsule()).padding(4)
            }
            .allowsHitTesting(false)
            .accessibilityElement(children: .ignore)
            .accessibilityLabel("Last terminal screen")
            .accessibilityValue(Text(verbatim: text))
    }
}
