// ABOUTME: Shows a reported terminal title alongside the agent identity and location.
// ABOUTME: Uses the same labels for live Go To rows and last-seen Home rows.
import SwiftUI

struct AgentSelectorLabel: View {
    let name: String
    let terminalTitle: String?
    let workspace: String
    let tab: String
    var host = ""
    var session = ""
    var detail = ""
    let font: Font
    var paneTitle: String?
    var isAgent = true
    var address: SSHAddress?

    var title: String? {
        guard terminalTitle != name else { return nil }
        return Self.displayTitle(terminalTitle, address: address)
    }

    static func displayTitle(_ terminalTitle: String?, address: SSHAddress?) -> String? {
        guard let terminalTitle, !terminalTitle.isEmpty else { return nil }
        if let address, terminalTitle.hasPrefix(address.username + "@") {
            let target = terminalTitle.dropFirst(address.username.count + 1)
            if target == address.hostname || target == address.endpoint { return address.hostname }
            // Shells may report their local hostname even when SSH connects through an alias.
            let path = target.range(of: #":\s*(?=[~/])"#, options: .regularExpression)
            let host = target[..<(path?.lowerBound ?? target.endIndex)]
            if !host.isEmpty, path != nil || !host.contains("."),
               host.allSatisfy({ $0.isLetter || $0.isNumber || ".-_".contains($0) }) {
                return String(host)
            }
        }
        return terminalTitle
    }

    var heading: AttributedString {
        Self.heading(pane: paneTitle ?? tab, title: title ?? name,
                     titleColor: title == nil && isAgent ? Self.agentColor : .primary)
    }

    static func heading(pane: String, title: String, titleColor: Color = .primary) -> AttributedString {
        var result = AttributedString(pane)
        result.swiftUI.foregroundColor = tabColor
        guard !title.isEmpty, title != pane else { return result }
        if !pane.isEmpty {
            var separator = AttributedString(" · ")
            separator.swiftUI.foregroundColor = .secondary
            result += separator
        }
        var text = AttributedString(title)
        text.swiftUI.foregroundColor = titleColor
        return result + text
    }

    var context: AttributedString {
        subtitle(includingName: isAgent && title != nil && name != (paneTitle ?? tab))
    }

    func subtitle(includingName: Bool) -> AttributedString {
        var result = AttributedString()
        func append(_ text: String, color: Color, separator: String = " · ") {
            guard !text.isEmpty else { return }
            if !result.characters.isEmpty {
                var divider = AttributedString(separator)
                divider.swiftUI.foregroundColor = .secondary
                result += divider
            }
            var part = AttributedString(text)
            part.swiftUI.foregroundColor = color
            result += part
        }
        append(workspace, color: Self.directoryColor)
        if let paneTitle, paneTitle != tab { append(tab, color: Self.tabColor, separator: " › ") }
        append(host, color: Self.hostColor)
        append(session, color: Self.sessionColor)
        append(detail, color: .secondary)
        if includingName { append(name, color: Self.agentColor) }
        return result
    }

    private static let directoryColor = SessionChrome.ink(light: 0x166353, dark: 0x9DDAC9)
    private static let tabColor = SessionChrome.ink(light: 0x805100, dark: 0xF3CB82)
    private static let hostColor = SessionChrome.ink(light: 0x944261, dark: 0xF4B0C3)
    private static let sessionColor = SessionChrome.ink(light: 0x345D91, dark: 0xA5C8FF)
    private static let agentColor = SessionChrome.ink(light: 0x67418D, dark: 0xD6B8F6)

    var body: some View {
        VStack(alignment: .leading, spacing: 3) {
            Text(heading).font(font).lineLimit(2)
            Text(context)
                .font(.footnote)
        }
    }
}

struct AgentRowBadge: View {
    let identity: String?
    let activity: PaneActivity?
    let background: Color
    let statusColor: Color

    var body: some View {
        ZStack(alignment: .bottomTrailing) {
            AgentBadge(identity: identity)
                .frame(width: 20, height: 20)
                .padding([.bottom, .trailing], 5)
            if let activity {
                activity.agentDot(in: statusColor)
                    .padding(1).background(background, in: Circle())
            }
        }
        .accessibilityHidden(true)
    }
}
