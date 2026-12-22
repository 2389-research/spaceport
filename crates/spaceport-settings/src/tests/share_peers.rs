// ABOUTME: Checks that Spaceport stores explicit peer tickets in order.
// ABOUTME: Covers the empty default, parsing, order and the local writer.
use super::*;

#[test]
fn share_peers_default_to_empty_and_load_as_strings() -> anyhow::Result<()> {
    assert!(Config::default().share_peers.is_empty());
    assert!(Config::parse("")?.share_peers.is_empty());
    let config = Config::parse("share_peers = ['first', 'second']\n")?;
    assert_eq!(config.share_peers, ["first", "second"]);
    assert!(config.unknown_keys.is_empty());
    assert!(Config::parse("share_peers = 'one'\n").is_err());
    assert!(Config::parse("share_peers = ['one', 2]\n").is_err());
    Ok(())
}

#[test]
fn share_peers_keep_their_order_through_a_load_and_write() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let local = temp.path().join("config.local.toml");
    let daemon = temp.path().join("absent.toml");
    fs::write(&local, "share_peers = ['second', 'first']\n")?;
    let loaded = Config::parse(&fs::read_to_string(&local)?)?;
    assert_eq!(loaded.share_peers, ["second", "first"]);

    let mut array = toml_edit::Array::new();
    array.push("second");
    array.push("first");
    assert!(Config::edit_key_at(
        &local,
        &daemon,
        "share_peers",
        Some(toml_edit::Value::Array(array))
    )?);
    let text = fs::read_to_string(&local)?;
    assert!(
        text.contains("share_peers = [\"second\", \"first\"]"),
        "{text}"
    );
    assert_eq!(Config::parse(&text)?.share_peers, ["second", "first"]);
    Ok(())
}
