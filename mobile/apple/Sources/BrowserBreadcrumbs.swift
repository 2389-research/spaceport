// ABOUTME: Shows the current browser scope below its tappable ancestors.
// ABOUTME: Keeps long host, session, and workspace names accessible at narrow widths.
import SwiftUI

struct BrowserBreadcrumbs: View {
    struct Item: Identifiable {
        let title: String
        let id: String
        let open: (() -> Void)?
    }

    let items: [Item]

    var body: some View {
        VStack(alignment: .leading, spacing: 2) {
            if items.count > 1 {
                HStack(spacing: 5) {
                    ForEach(items.dropLast()) { item in
                        if let open = item.open {
                            Button(action: open) {
                                ViewThatFits(in: .horizontal) {
                                    Text(verbatim: item.title).fixedSize()
                                    if item.id == items.first?.id {
                                        Image(systemName: "house")
                                    } else {
                                        Text(verbatim: item.title).lineLimit(1).truncationMode(.middle)
                                    }
                                }
                                .frame(minWidth: 44, minHeight: 44)
                                .contentShape(Rectangle())
                            }
                            .accessibilityLabel(Text(verbatim: item.title))
                            .accessibilityIdentifier(item.id)
                        }
                        Image(systemName: "chevron.forward").font(.caption2)
                            .foregroundStyle(.secondary).accessibilityHidden(true)
                    }
                }
                .font(.subheadline)
            }
            if let current = items.last {
                Text(verbatim: current.title)
                    .font(.title2.bold())
                    .lineLimit(2).truncationMode(.middle)
                    .accessibilityAddTraits(.isHeader)
                    .accessibilityIdentifier(current.id)
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}

/// Share one set of actions between the inline browser heading and the Duo's native toolbar.
struct BrowserActions<Actions: View>: View {
    @Environment(\.usesSideActions) private var side
    let spacing: CGFloat
    let returnToTerminal: (() -> Void)?
    @ViewBuilder let actions: Actions

    var body: some View {
        if side {
            Color.clear.frame(height: 0)
                .toolbar {
                    ToolbarItemGroup(placement: .topBarTrailing) { actions }
                    ToolbarItemGroup(placement: .bottomBar) { returnButton }
                }
        } else {
            HStack(spacing: spacing) {
                actions
                returnButton
            }
        }
    }

    @ViewBuilder private var returnButton: some View {
        if let returnToTerminal {
            if side {
                Button("Return to terminal", systemImage: "terminal", action: returnToTerminal)
                    .labelStyle(.iconOnly)
                    .accessibilityIdentifier("browser.terminal")
            } else {
                Button(action: returnToTerminal) {
                    ViewThatFits(in: .horizontal) {
                        Label("Return to terminal", systemImage: "terminal").fixedSize()
                        Label("Terminal", systemImage: "terminal").fixedSize()
                        Image(systemName: "terminal").frame(width: 44, height: 44)
                    }
                    .font(.subheadline.weight(.semibold)).frame(minWidth: 44, minHeight: 44)
                }
                .accessibilityLabel("Return to terminal")
                .accessibilityIdentifier("browser.terminal")
            }
        }
    }
}
