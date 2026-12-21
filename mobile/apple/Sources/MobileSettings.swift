// ABOUTME: Presents device identity, terminal and agent preferences, and the app version.
// ABOUTME: Edits the same keyboard pages and Compose preference the session reads.
import SwiftUI

struct MobileSettings: View {
    let hosts: [SavedHost]
    let openHostDetails: (UUID) -> Void
    @ObservedObject private var agentActivity = AgentLiveActivity.shared
    @AppStorage(TerminalAppearance.preference) private var appearance = TerminalAppearance.dark
    @AppStorage(TerminalPreferences.textSize) private var savedTextSize: Int?
    @AppStorage(TerminalPreferences.toolbarKeys) private var keys = TerminalKeyPages.standard
    @AppStorage(TerminalPreferences.composeReturn) private var pressReturn = TerminalPreferences.defaultComposeReturn

    // The one Briefing entry choice, stored the way every other setting is, so the
    // next agent visit reads the switch this screen wrote. Switching it writes
    // this key alone: no session ends, reconnects or replays input, and each draft
    // keeps the text and recipient it had.
    @AppStorage(BriefingEntry.preference) private var entry = BriefingEntry.existing

    private var opensBriefing: Binding<Bool> {
        Binding(get: { entry == .briefing },
                set: { entry = $0 ? .briefing : .existing })
    }

    private var textSize: Binding<Int> {
        Binding(get: { savedTextSize ?? TerminalPreferences.defaultTextSize },
                set: { savedTextSize = $0 })
    }

    var body: some View {
        Form {
            PhoneKeySettings(hosts: hosts, openHostDetails: openHostDetails)
            Section {
                Toggle("Live Activities", isOn: Binding(
                    get: { agentActivity.isEnabled },
                    set: { agentActivity.setEnabled($0) }
                ))
                .accessibilityIdentifier("settings.liveActivity")
                Toggle("Open Agents in Briefing", isOn: opensBriefing)
                    .accessibilityIdentifier("settings.briefingEntry")
            } header: {
                Text("Agents")
            } footer: {
                Text("Show agent counts on the Lock Screen and Dynamic Island. Opening agents in Briefing changes what the next agent you tap opens: its session's Briefing roster, which shows each agent and how recently Spaceport saw it. Terminal still opens the existing live session, and open terminals keep their connection and draft.")
            }
            Section {
                Picker("Appearance", selection: $appearance) {
                    Text("Light").tag(TerminalAppearance.light)
                    Text("Dark").tag(TerminalAppearance.dark)
                }
                .pickerStyle(.segmented).accessibilityIdentifier("settings.appearance")
                Stepper(value: textSize, in: TerminalPreferences.textRange) {
                    LabeledContent("Text Size", value: "\(textSize.wrappedValue) pt")
                }
                .accessibilityIdentifier("settings.textSize")
                NavigationLink {
                    ToolbarKeyEditor(keys: $keys)
                } label: {
                    LabeledContent("Toolbar Keys", value: "\(keys.keys.count) keys")
                }
                .accessibilityIdentifier("settings.toolbarKeys")
                Toggle(TerminalPreferences.pressReturnLabel, isOn: $pressReturn)
                    .tint(.green)
                    .accessibilityIdentifier("settings.composeReturn")
            } header: {
                Text("Terminal")
            } footer: {
                Text("The toolbar keys wrap to fit the screen; swipe for the rest. Hold the space bar and drag to move the cursor.")
            }
            Section {
                LabeledContent("Version", value: version)
            } header: { Text("About") }
        }
        .textCase(nil).navigationTitle("Settings")
    }

    private var version: String {
        let info = Bundle.main.infoDictionary ?? [:]
        let version = info["CFBundleShortVersionString"] as? String ?? "—"
        let build = info["CFBundleVersion"] as? String ?? "—"
        return "\(version) (\(build))"
    }
}

private struct ToolbarKeyEditor: View {
    @Binding var keys: TerminalKeyPages

    var body: some View {
        Form {
            // One flat, ordered list: the toolbar wraps it to the screen's
            // width, so slots here are positions, not display pages.
            ForEach(keys.keys.indices, id: \.self) { index in
                Picker("Key \(index + 1)", selection: selection(index: index)) {
                    ForEach(TerminalKey.allCases, id: \.self) { key in
                        Text(key.title).tag(key)
                    }
                }
                .pickerStyle(.menu)
                .accessibilityIdentifier("toolbar.key.\(index)")
            }
            // The toolbar needs at least one key, so the last slot keeps no
            // delete action: swipe-to-delete would be refused and snap back.
            .onDelete { offsets in
                guard keys.keys.count > offsets.count else { return }
                keys.delete(at: offsets)
            }
            Section {
                Button("Add Key", systemImage: "plus") { keys.append(.esc) }
                    .disabled(!keys.canAddKey)
                    .accessibilityIdentifier("toolbar.key.add")
            } footer: {
                Text("Up to 16 keys. The toolbar wraps them to fit the screen; swipe the keys for the rest.")
            }
        }
        .navigationTitle("Toolbar Keys")
        .navigationBarTitleDisplayMode(.inline)
    }

    private func selection(index: Int) -> Binding<TerminalKey> {
        Binding {
            // A menu can finish its dismissal after its row has left the Form.
            keys.keys.indices.contains(index) ? keys.keys[index] : .esc
        } set: { key in
            keys.replace(index: index, with: key)
        }
    }
}
