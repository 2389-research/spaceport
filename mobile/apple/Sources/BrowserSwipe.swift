// ABOUTME: Maps a drag to the shared browser's horizontal position.
// ABOUTME: Reserves the browser edges for navigation while rows keep their own gestures.
import Foundation

enum BrowserSwipe {
    enum Edge { case parent, terminal }
    static let edgeWidth: CGFloat = 24

    static func offset(open: Bool, drag: CGFloat, width: CGFloat) -> CGFloat {
        min(width, max(0, (open ? width : 0) + drag))
    }

    static func edge(start: CGFloat, translation: CGSize, width: CGFloat) -> Edge? {
        let dx = translation.width
        guard width > 0, abs(dx) > 1.5 * abs(translation.height) else { return nil }
        if start <= edgeWidth, dx > 0 { return .parent }
        if start >= width - edgeWidth, dx < 0 { return .terminal }
        return nil
    }
}
