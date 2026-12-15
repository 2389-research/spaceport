// ABOUTME: Verify native Rex window order and per-pane geometry from the split tree.
// ABOUTME: Keep overlapping floating layers separate from their underlying tiles.
use super::*;
use serde_json::Value;

// Reduced from session.view on Rex 1.0.1. A floating layer also uses window coordinates.
fn view() -> Value {
    json!({
        "session_id":"s", "revision":8,"active_window_id":"right",
        "windows":[
            {"window_id":"left","label":"same","layers":[
                {"layer_id":"empty","kind":"tiled","bounds":[0,0,1,1],"layout":null,"blocks":null}
            ]},
            {"window_id":"right","label":"same","focused_block_id":"editor","layers":[
                {"layer_id":"base","kind":"tiled","bounds":[0,0,1,1],
                 "layout":{"rect":[0,0,1,1],"block_id":"under"},"blocks":[{"block_id":"under"}]},
                {"layer_id":"overlay","kind":"floating","bounds":[0.1,0.15,0.55,0.7],
                 "layout":{"rect":[0.1,0.15,0.55,0.7],"split":{
                    "direction":"horizontal","ratio":0.6,
                    "before":{"rect":[0.1,0.15,0.33,0.7],"block_id":"log"},
                    "after":{"rect":[0.43,0.15,0.22000000000000003,0.7],"block_id":"editor"}
                 }},"blocks":[{"block_id":"editor"},{"block_id":"log"}]}
            ]}
        ]
    })
}

#[test]
fn a_split_requires_both_branches() {
    assert!(serde_json::from_value::<View>(view()).is_ok());
    let mut input = view();
    input["windows"][1]["layers"][1]["layout"]["split"]["after"] = Value::Null;
    assert!(serde_json::from_value::<View>(input).is_err());
}

#[test]
fn split_leaf_identity_preserves_window_order_and_layer_geometry() -> Result<()> {
    let view: View = serde_json::from_value(view())?;
    let panes = view.placements(&mut Scan::default())?;
    let editor = &panes["editor"];
    assert_eq!(editor.window, "right");
    assert_eq!(editor.layer, "overlay");
    assert_eq!(
        editor.placement,
        crate::Placement {
            active_window: true,
            focused: true,
            layer_index: 1,
            rect: [0.43, 0.15, 0.22, 0.7],
            window_index: 1,
            window_label: "same".into()
        }
    );
    assert_eq!(panes["under"].placement.rect, [0., 0., 1., 1.]);
    assert_eq!(panes["under"].placement.layer_index, 0);
    assert!(!panes["log"].placement.focused);
    let mut full = Scan {
        bytes: MAX_ROSTER_BYTES,
        ..Default::default()
    };
    assert!(matches!(
        view.placements(&mut full),
        Err(crate::Error::TooLarge)
    ));
    Ok(())
}

#[test]
fn malformed_or_ambiguous_splits_never_reassign_a_pane() -> Result<()> {
    for (path, bad) in [
        ("/active_window_id", json!("missing")),
        ("/windows/1/focused_block_id", json!("missing")),
        ("/windows/0/window_id", json!("right")),
        ("/windows/1/layers/0/layer_id", json!("overlay")),
        ("/windows/1/layers/1/blocks/1/block_id", json!("editor")),
        (
            "/windows/1/layers/1/layout/split/before/block_id",
            json!("editor"),
        ),
        ("/windows/1/layers/1/layout/split/ratio", json!(1)),
        (
            "/windows/1/layers/1/layout/split/after/rect",
            json!([0.1, 0.15, 0.22, 0.7]),
        ),
        ("/windows/1/layers/0/blocks", json!([])),
        ("/windows/1/layers/0/layout", Value::Null),
    ] {
        let mut input = view();
        *input.pointer_mut(path).ok_or(Error::Invalid)? = bad;
        let view: View = serde_json::from_value(input)?;
        assert!(
            matches!(
                view.placements(&mut Scan::default()),
                Err(crate::Error::Identity)
            ),
            "{path}"
        );
    }
    Ok(())
}

#[cfg(all(any(target_os = "macos", target_os = "linux"), feature = "terminal"))]
#[test]
fn a_screen_belongs_to_one_terminal_at_one_revision() -> Result<()> {
    let mut input = view();
    input["windows"][1]["layers"][1]["blocks"][0]["creator_name"] = json!(TERMINAL);
    let reply = Reply {
        body: serde_json::value::to_raw_value(&input)?,
        seq: 0,
    };
    check_screen(&reply, "s", "editor", 8)?;
    for (session, block, revision, moving) in [
        ("s", "under", 8, false),
        ("elsewhere", "editor", 8, false),
        ("s", "missing", 8, true),
        ("s", "editor", 9, true),
    ] {
        let result = check_screen(&reply, session, block, revision);
        assert!(result.is_err());
        assert_eq!(
            matches!(result, Err(crate::Error::Control(Error::Moving))),
            moving
        );
    }
    Ok(())
}
