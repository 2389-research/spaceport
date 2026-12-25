// ABOUTME: Offers Open Link for a single selected web address in live panes and terminal popups.
// ABOUTME: Confirms the captured destination before handing it to iOS.
import UIKit

@MainActor
final class TerminalLinkMenu: NSObject, UITextViewDelegate {
    private weak var dialog: UIAlertController?

    func items(_ actions: [UIMenuElement], selection: String?, in view: UIView) -> [UIMenuElement] {
        guard let selection, let url = GhosttyPaneSurface.selectedWebURL(selection) else { return actions }
        let open = UIAction(title: "Open Link", image: UIImage(systemName: "safari")) { [weak self, weak view] _ in
            guard let view else { return }
            self?.confirm(url, from: view)
        }
        if let result = inserting(open, afterCopyIn: actions) { return result }
        // Keep the action visible when UIKit supplies no recognizable Copy command.
        return [open] + actions
    }

    private func inserting(_ open: UIAction, afterCopyIn actions: [UIMenuElement]) -> [UIMenuElement]? {
        var result = actions
        for (index, item) in actions.enumerated() {
            if (item as? UIAction)?.identifier.rawValue == "terminal.copy"
                || (item as? UICommand)?.action == #selector(UIResponderStandardEditActions.copy(_:)) {
                result.insert(open, at: index + 1)
                return result
            }
            if let menu = item as? UIMenu, let children = inserting(open, afterCopyIn: menu.children) {
                result[index] = menu.replacingChildren(children)
                return result
            }
        }
        return nil
    }

    func textView(_ textView: UITextView, editMenuForTextIn range: NSRange,
                  suggestedActions: [UIMenuElement]) -> UIMenu? {
        guard let selection = Range(range, in: textView.text) else { return nil }
        let actions = items(suggestedActions, selection: String(textView.text[selection]), in: textView)
        return UIMenu(children: actions)
    }

    private func presenter(for view: UIView) -> UIViewController? {
        guard !view.accessibilityElementsHidden, var presenter = view.window?.rootViewController else { return nil }
        // Select All presents the terminal text in a sheet. Never present over an unrelated sheet.
        while let presented = presenter.presentedViewController {
            guard let content = presented.viewIfLoaded, view.isDescendant(of: content) else { return nil }
            presenter = presented
        }
        return presenter
    }

    func confirm(_ url: URL, from view: UIView) {
        guard let presenter = presenter(for: view) else { return }
        let alert = UIAlertController(title: "Open link?", message: url.absoluteString, preferredStyle: .alert)
        alert.addAction(UIAlertAction(title: "Cancel", style: .cancel))
        alert.addAction(UIAlertAction(title: "Open", style: .default) { [weak self, weak view] _ in
            guard self != nil, let view, view.window != nil, !view.accessibilityElementsHidden else { return }
            UIApplication.shared.open(url) { [weak self, weak view] accepted in
                if !accepted, let view { self?.showFailure(from: view) }
            }
        })
        dialog = alert
        presenter.present(alert, animated: true)
    }

    func showFailure(from view: UIView) {
        guard let presenter = presenter(for: view) else { return }
        let alert = UIAlertController(title: "Could not open link", message: nil, preferredStyle: .alert)
        alert.addAction(UIAlertAction(title: "OK", style: .default))
        dialog = alert
        presenter.present(alert, animated: true)
    }

    func dismiss() { dialog?.dismiss(animated: false) }
}
