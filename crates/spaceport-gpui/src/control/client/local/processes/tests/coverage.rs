use super::*;

#[test]
fn the_cli_states_how_many_processes_it_did_not_list() {
    let listing = Listing {
        rows: vec![
            row(100, Some(1), 0, Some(1.)),
            row(200, Some(100), 1, Some(2.)),
            row(300, Some(200), 2, Some(3.)),
        ],
        hidden: 37,
        cpu: 42.5,
        memory: 128 << 20,
    };
    let tree = Tree::new("w_1:p1", &listing);
    let json = serde_json::to_value(&tree).unwrap();
    assert_eq!(
        json["processes"].as_array().unwrap().len(),
        listing.rows.len()
    );
    assert_eq!(json["hidden"], 37);
    assert_eq!(json["cpu"], 42.5);
    assert_eq!(json["memory"], 128_u64 << 20);

    let output = text(&tree);
    assert_eq!(output.lines().count(), 1 + listing.rows.len() + 1);
    assert_eq!(
        output.lines().last(),
        Some("40 processes under pane w_1:p1, 42.5% CPU, 128.0 MiB (37 not listed)")
    );
}
