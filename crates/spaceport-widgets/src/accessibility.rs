//! Small pieces the chrome uses to tell screen readers what GPUI's own
//! `aria_*` setters cannot, through AccessKit.

use gpui::{
    AccessibleAction, App, Context, StatefulInteractiveElement, WeakEntity, Window,
    accesskit::ActionData,
};

/// Tell assistive technology that the control is unavailable. The platform
/// decides how to announce it. This flag does not remove GPUI actions, so
/// callers must also prevent activation when the control is disabled.
pub fn disabled<E: StatefulInteractiveElement>(element: E, disabled: bool) -> E {
    if !disabled {
        return element;
    }
    element.a11y_synthetic_children(|builder| builder.parent_node().set_disabled())
}

/// A screen reader's action listener that runs `f` on a view, with the window.
pub fn update<T: 'static>(
    view: WeakEntity<T>,
    f: impl Fn(&mut T, &mut Window, &mut Context<T>) + 'static,
) -> impl FnMut(Option<&ActionData>, &mut Window, &mut App) + 'static {
    move |_, window, cx| {
        let _ = view.update(cx, |this, cx| f(this, window, cx));
    }
}

/// Gives an element that folds content the expanded state and the Expand and
/// Collapse actions, which run the same `toggle` as a click on it. AccessKit
/// only asks for the action that changes the state, so both toggle.
pub fn expandable<T: 'static, E: StatefulInteractiveElement>(
    element: E,
    expanded: bool,
    view: WeakEntity<T>,
    toggle: impl Fn(&mut T, &mut Window, &mut Context<T>) + Clone + 'static,
) -> E {
    element
        .aria_expanded(expanded)
        .on_a11y_action(
            AccessibleAction::Expand,
            update(view.clone(), toggle.clone()),
        )
        .on_a11y_action(AccessibleAction::Collapse, update(view, toggle))
}

#[cfg(test)]
mod tests;
