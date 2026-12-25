// ABOUTME: Uses the Spaceport paperback cover to introduce the first SSH connection.
// ABOUTME: Keeps setup usable on narrow screens and with larger text.
import SwiftUI

struct WelcomeCover: View {
    @Environment(\.colorScheme) private var scheme
    @Environment(\.dynamicTypeSize) private var dynamicTypeSize
    @ScaledMetric private var titleSize: CGFloat = 34
    let addHost: () -> Void
    let settings: () -> Void

    var body: some View {
        let navy = Color(red: 23/255, green: 19/255, blue: 46/255)
        let cream = Color(red: 246/255, green: 236/255, blue: 214/255)
        let flame = Color(red: 244/255, green: 116/255, blue: 28/255)
        GeometryReader { proxy in
            let wide = proxy.size.width >= 620 && !dynamicTypeSize.isAccessibilitySize
            let layout = wide ? AnyLayout(HStackLayout(spacing: 32)) : AnyLayout(VStackLayout(spacing: 24))
            let artHeight = proxy.size.height * (wide ? 0.66 : 0.34)
            let artSize = max(0, min(wide ? 320 : 248, proxy.size.width * (wide ? 0.37 : 0.72), artHeight))
            ScrollView {
                layout {
                    if let painting = UIImage(named: "rocket-560.webp") {
                        Image(uiImage: painting).resizable().scaledToFit()
                            .frame(width: artSize, height: artSize)
                            .overlay { Rectangle().strokeBorder(flame, lineWidth: 2) }
                            .accessibilityHidden(true)
                    }
                    VStack(alignment: wide ? .leading : .center, spacing: 14) {
                        Text("Spaceport").textCase(.uppercase)
                            .font(.system(size: titleSize, weight: .heavy)).fontWidth(.expanded)
                            .lineLimit(1).minimumScaleFactor(0.45)
                            .accessibilityAddTraits(.isHeader).accessibilityIdentifier("home.welcome.title")
                        Text("Add your first host").font(.title2.bold())
                        Text("Connect over SSH to a host with a POSIX shell and Herdr installed.")
                            .font(.system(.body, design: .serif))
                            .fixedSize(horizontal: false, vertical: true)
                        Button("Add Host", systemImage: "plus", action: addHost)
                            .buttonStyle(.borderedProminent).buttonBorderShape(.capsule).controlSize(.large)
                            .tint(flame).foregroundStyle(navy)
                            .accessibilityIdentifier("home.empty.addHost")
                    }
                    .multilineTextAlignment(wide ? .leading : .center)
                    .frame(maxWidth: 350, alignment: wide ? .leading : .center)
                }
                .padding(24)
                .frame(maxWidth: .infinity, minHeight: proxy.size.height, alignment: .center)
            }
        }
        .safeAreaInset(edge: .top, spacing: 0) {
            Button(action: settings) {
                Image(systemName: "gearshape").frame(width: 44, height: 44).contentShape(Rectangle())
            }
            .buttonStyle(.plain).accessibilityLabel("Settings").accessibilityIdentifier("Settings")
            .padding(.trailing, 12).frame(maxWidth: .infinity, alignment: .trailing)
        }
        .foregroundStyle(scheme == .dark ? cream : navy)
        .background((scheme == .dark ? navy : cream).ignoresSafeArea())
    }
}
