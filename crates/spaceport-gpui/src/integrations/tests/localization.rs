use super::*;
use spaceport_i18n::{Locale, Pseudo};

#[::std::prelude::v1::test]
fn response_errors_show_their_display_text() {
    assert_eq!(
        ResponseError::Invalid.to_string(),
        "Invalid integration response from the daemon."
    );
    assert_eq!(
        ResponseError::Limit.to_string(),
        "Integration response exceeds the display limits."
    );
    let response = json!({"error": {"code": "denied", "message": "permission denied"}});
    let daemon = parse_list(&response, Method::IntegrationList).unwrap_err();
    assert_eq!(daemon.to_string(), "denied: permission denied");
}

#[gpui::test]
fn load_shows_the_localized_connection_error(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    view.update(cx, |view, cx| {
        for pseudo in Pseudo::ALL {
            crate::i18n::show(&pseudo.locale());
            view.load_integrations(cx);
            assert_eq!(
                view.integrations.error,
                Some(crate::Error::NotConnected.to_string())
            );
        }
        crate::i18n::show(&Locale::FALLBACK);
    });
}

#[gpui::test]
fn install_and_inbox_failures_use_the_panel_locale(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    view.update(cx, |view, cx| {
        let endpoint = &mut view.endpoints[0];
        endpoint.live_mut().status = crate::state::ConnectionStatus::Connected;
        endpoint.live_mut().snapshot = view.live.snapshot.clone();
        let inbox = endpoint.connection.integrations.clone();
        view.integrations.scope = Some(Scope {
            endpoint: endpoint.id.clone(),
            host: endpoint.label.clone(),
            epoch: view.selection_epoch,
            generation: endpoint.generation,
            boot: view.live.snapshot.as_ref().unwrap().boot_id.clone(),
            inbox: inbox.clone(),
        });
        view.integrations.rows = parse_list(&list(), Method::IntegrationList).unwrap();
        let target = view.integrations.rows[0].target.clone();
        for pseudo in Pseudo::ALL {
            crate::i18n::show(&pseudo.locale());
            view.install_integration(target.clone(), cx);
            assert_eq!(
                view.integrations.error,
                Some(spaceport_client::Error::UnsupportedMethod.to_string())
            );
            let list = Operation::List(Method::IntegrationList);
            let install = Operation::Install {
                target: target.clone(),
                method: Method::IntegrationInstall,
            };
            let oversized = json!({"result": {"type": "integration_install", "target": target,
                "details": {"messages": vec!["x"; MAX_MESSAGES + 1]}}});
            for (operation, response, expected) in [
                (
                    list.clone(),
                    Err(crate::Error::ConnectionBusy),
                    crate::Error::ConnectionBusy.to_string(),
                ),
                (
                    list.clone(),
                    Ok(json!({})),
                    ResponseError::Invalid.to_string(),
                ),
                (install, Ok(oversized), ResponseError::Limit.to_string()),
                (
                    list,
                    Ok(json!({"error": {"code": "denied", "message": "no"}})),
                    "denied: no".into(),
                ),
            ] {
                view.integrations.pending = Some(("request".into(), operation));
                inbox.lock().unwrap().pending = Some(("request".into(), Some(response)));
                view.poll_integrations(cx);
                assert_eq!(view.integrations.error, Some(expected));
            }
        }
        crate::i18n::show(&Locale::FALLBACK);
    });
}
