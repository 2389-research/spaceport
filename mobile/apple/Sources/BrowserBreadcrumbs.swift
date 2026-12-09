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
                                Text(verbatim: item.title)
                                    .lineLimit(1).truncationMode(.middle).frame(minHeight: 44)
                            }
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
