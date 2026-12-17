// ABOUTME: Check named list fields against the negotiated Rex schemas.
// ABOUTME: An absent list must never look like an empty server.
use super::*;

mod layout;
mod performance;

#[test]
fn require_nullable_snapshot_lists() {
    fn check<T: DeserializeOwned>(field: &str) {
        assert!(serde_json::from_str::<T>("{}").is_err(), "{field}");
        assert!(
            serde_json::from_value::<T>(json!({field:null})).is_ok(),
            "{field}"
        );
        assert!(
            serde_json::from_value::<T>(json!({field:[]})).is_ok(),
            "{field}"
        );
    }
    check::<Catalog>("sessions");
    check::<Listing>("blocks");
    check::<Members>("clients");
}
