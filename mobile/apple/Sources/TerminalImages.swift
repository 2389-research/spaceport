// ABOUTME: Draws the images Herdr places in a pane over Ghostty's text.
// ABOUTME: Decodes untrusted image bytes off the main thread under size and memory limits.
import ImageIO
import UIKit

/// Decodes remote image bytes. The result may be smaller than the original.
enum TerminalImageDecoder {
    /// Longest side kept. No current iPhone or iPad terminal shows more.
    static let maxSide = 2_752
    /// Kitty and Ghostty refuse longer sides.
    static let maxSourceSide = 10_000
    static let maxSourcePixels = 32 * 1024 * 1024

    static func decode(_ image: MobileImage) -> CGImage? {
        let width = Int(image.width), height = Int(image.height)
        guard (1...maxSourceSide).contains(width), (1...maxSourceSide).contains(height),
              width * height <= maxSourcePixels else { return nil }
        switch image.format {
        case .png: return png(image.data, width: width, height: height)
        case .rgb: return raw(image.data, width: width, height: height, channels: 3)
        case .rgba: return raw(image.data, width: width, height: height, channels: 4)
        }
    }

    private static func png(_ data: Data, width: Int, height: Int) -> CGImage? {
        let options = [kCGImageSourceShouldCache: false] as CFDictionary
        guard let source = CGImageSourceCreateWithData(data as CFData, options),
              CGImageSourceGetType(source) as String? == "public.png",
              let facts = CGImageSourceCopyPropertiesAtIndex(source, 0, options) as? [CFString: Any],
              // The header must agree with the size already checked, before any pixels are decoded.
              facts[kCGImagePropertyPixelWidth] as? Int == width,
              facts[kCGImagePropertyPixelHeight] as? Int == height else { return nil }
        return CGImageSourceCreateThumbnailAtIndex(source, 0, [
            kCGImageSourceCreateThumbnailFromImageAlways: true,
            kCGImageSourceShouldCacheImmediately: true,
            kCGImageSourceThumbnailMaxPixelSize: min(maxSide, max(width, height)),
        ] as CFDictionary)
    }

    private static func raw(_ data: Data, width: Int, height: Int, channels: Int) -> CGImage? {
        guard data.count == width * height * channels, let provider = CGDataProvider(data: data as CFData),
              let space = CGColorSpace(name: CGColorSpace.sRGB) else { return nil }
        let alpha: CGImageAlphaInfo = channels == 4 ? .last : .none
        guard let full = CGImage(width: width, height: height, bitsPerComponent: 8, bitsPerPixel: channels * 8,
                                 bytesPerRow: width * channels, space: space, bitmapInfo: CGBitmapInfo(rawValue: alpha.rawValue),
                                 provider: provider, decode: nil, shouldInterpolate: true, intent: .defaultIntent)
        else { return nil }
        // Draw once here so the main thread never converts pixels.
        let scale = min(1, Double(maxSide) / Double(max(width, height)))
        let fit = (width: max(1, Int(Double(width) * scale)), height: max(1, Int(Double(height) * scale)))
        guard let context = CGContext(data: nil, width: fit.width, height: fit.height, bitsPerComponent: 8, bytesPerRow: 0,
                                      space: space, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue) else { return nil }
        context.draw(full, in: CGRect(x: 0, y: 0, width: fit.width, height: fit.height))
        return context.makeImage()
    }
}

/// A transparent layer on top of the terminal. Touches and VoiceOver pass through it.
@MainActor
final class TerminalImageView: UIView {
    private(set) var placements: [MobileImagePlacement] = []
    private var images: [UInt64: CGImage] = [:]
    private var layers: [CALayer] = []
    /// One cell in points.
    var cell = CGSize.zero { didSet { if cell != oldValue { place() } } }

    init() {
        super.init(frame: .zero)
        isUserInteractionEnabled = false
        isAccessibilityElement = false
        accessibilityElementsHidden = true
        clipsToBounds = true
        backgroundColor = .clear
    }

    required init?(coder: NSCoder) { nil }

    func show(_ placements: [MobileImagePlacement], images: [UInt64: CGImage]) {
        self.placements = placements
        self.images = images
        place()
    }

    static func frame(of placement: MobileImagePlacement, cell: CGSize) -> CGRect {
        CGRect(x: placement.x * cell.width, y: placement.y * cell.height,
               width: placement.width * cell.width, height: placement.height * cell.height)
    }

    private func place() {
        let ready = cell.width > 0 && cell.height > 0 ? placements.filter { images[$0.serial] != nil } : []
        // Text moves without animation, so its images must too.
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        defer { CATransaction.commit() }
        while layers.count > ready.count { layers.removeLast().removeFromSuperlayer() }
        while layers.count < ready.count {
            let added = CALayer()
            layer.addSublayer(added)
            layers.append(added)
        }
        for (target, placement) in zip(layers, ready) {
            target.contents = images[placement.serial]
            target.contentsRect = CGRect(x: placement.cropX, y: placement.cropY,
                                         width: placement.cropWidth, height: placement.cropHeight)
            target.frame = Self.frame(of: placement, cell: cell)
        }
    }
}

/// Follows one pane's images and keeps the pictures it is showing.
@MainActor
final class TerminalImages {
    /// Decoded bytes kept for one pane. Images past this stay blank.
    static let maxBytes = 96 * 1024 * 1024
    private let load: @Sendable (UInt64) -> MobileImage?
    private let changed: ([MobileImagePlacement], [UInt64: CGImage]) -> Void
    private var placements: [MobileImagePlacement] = []
    private var pictures: [UInt64: CGImage] = [:]
    /// Images that cannot be drawn. A resent image has a new serial.
    private var refused: Set<UInt64> = []
    /// Images that did not fit in memory. They get another chance when a picture leaves.
    private var waiting: Set<UInt64> = []
    private var received = 0
    private var decoding: Task<Void, Never>?

    init(load: @escaping @Sendable (UInt64) -> MobileImage?,
         changed: @escaping ([MobileImagePlacement], [UInt64: CGImage]) -> Void) {
        self.load = load
        self.changed = changed
    }

    func receive(_ next: [MobileImagePlacement]) {
        received += 1
        // Even an unchanged scene may now have bytes that an earlier load missed.
        defer { decodeNext() }
        guard next != placements else { return }
        placements = next
        let wanted = Set(next.map(\.serial))
        let held = pictures.count
        pictures = pictures.filter { wanted.contains($0.key) }
        if pictures.count < held { waiting = [] }
        refused.formIntersection(wanted)
        waiting.formIntersection(wanted)
        changed(placements, pictures)
    }

    func stop() {
        decoding?.cancel()
        decoding = nil
        placements = []
        pictures = [:]
        changed([], [:])
    }

    private func decodeNext() {
        guard decoding == nil,
              let serial = placements.lazy.map(\.serial).first(where: {
                  self.pictures[$0] == nil && !self.refused.contains($0) && !self.waiting.contains($0)
              })
        else { return }
        let load = load, scene = received
        decoding = Task { [weak self] in
            let (found, picture) = await Task.detached(priority: .userInitiated) {
                let image = load(serial)
                return (image != nil, image.flatMap(TerminalImageDecoder.decode))
            }.value
            guard let self, !Task.isCancelled else { return }
            decoding = nil
            if found {
                finish(serial, picture)
            } else if scene == received {
                // The session is between scenes. The next one starts this again.
                return
            }
            decodeNext()
        }
    }

    private func finish(_ serial: UInt64, _ picture: CGImage?) {
        // The image may have scrolled away while it decoded.
        guard placements.contains(where: { $0.serial == serial }) else { return }
        let used = pictures.values.reduce(0) { $0 + $1.bytesPerRow * $1.height }
        guard let picture else {
            refused.insert(serial)
            return
        }
        guard used + picture.bytesPerRow * picture.height <= Self.maxBytes else {
            waiting.insert(serial)
            return
        }
        pictures[serial] = picture
        changed(placements, pictures)
    }
}
