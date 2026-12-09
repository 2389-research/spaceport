// ABOUTME: Gives a horizontal browser edge drag exclusive ownership before a list row can select.
// ABOUTME: Leaves touches inside the list and vertical scrolling to UIKit.
import SwiftUI
import UIKit

struct BrowserEdgeGestures: UIViewRepresentable {
    var terminalAvailable = true
    let changed: (CGFloat) -> Void
    let completed: (BrowserSwipe.Edge) -> Void

    func makeUIView(context: Context) -> Marker { Marker() }

    func updateUIView(_ marker: Marker, context: Context) {
        marker.callbacks = self
    }

    static func dismantleUIView(_ marker: Marker, coordinator: ()) {
        marker.detach()
    }

    final class Marker: UIView, UIGestureRecognizerDelegate {
        var callbacks: BrowserEdgeGestures?
        private var start: CGFloat = 0
        private var edge: BrowserSwipe.Edge?
        private lazy var pan: UIPanGestureRecognizer = {
            let pan = UIPanGestureRecognizer(target: self, action: #selector(moved))
            pan.maximumNumberOfTouches = 1
            pan.allowedTouchTypes = [NSNumber(value: UITouch.TouchType.direct.rawValue)]
            pan.delegate = self
            return pan
        }()

        override func didMoveToWindow() {
            super.didMoveToWindow()
            detach()
            guard window != nil else { return }
            // Listen on the browser's hosting view without covering its buttons or scroll view.
            var responder = next
            while let next = responder {
                if let controller = next as? UIViewController {
                    controller.view.addGestureRecognizer(pan)
                    break
                }
                responder = next.next
            }
        }

        func detach() { pan.view?.removeGestureRecognizer(pan) }

        func gestureRecognizer(_ gestureRecognizer: UIGestureRecognizer, shouldReceive touch: UITouch) -> Bool {
            let point = touch.location(in: self)
            start = point.x
            guard bounds.contains(point) else { return false }
            return point.x <= BrowserSwipe.edgeWidth ||
                (callbacks?.terminalAvailable == true && point.x >= bounds.width - BrowserSwipe.edgeWidth)
        }

        override func gestureRecognizerShouldBegin(_ gestureRecognizer: UIGestureRecognizer) -> Bool {
            let velocity = pan.velocity(in: window)
            edge = BrowserSwipe.edge(start: start, translation: CGSize(width: velocity.x, height: velocity.y), width: bounds.width)
            return edge != nil
        }

        func gestureRecognizer(_ gestureRecognizer: UIGestureRecognizer,
                               shouldBeRequiredToFailBy other: UIGestureRecognizer) -> Bool {
            other is UIPanGestureRecognizer || other is UITapGestureRecognizer
        }

        @objc private func moved() {
            let delta = pan.translation(in: window)
            switch pan.state {
            case .began, .changed:
                if edge == .terminal { callbacks?.changed(min(0, delta.x)) }
            case .ended:
                if let edge, abs(delta.x) >= 56,
                   edge == BrowserSwipe.edge(start: start, translation: CGSize(width: delta.x, height: delta.y), width: bounds.width) {
                    callbacks?.completed(edge)
                }
                callbacks?.changed(0)
            case .cancelled, .failed: callbacks?.changed(0)
            default: break
            }
        }
    }
}
