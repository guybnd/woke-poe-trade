//! With --features test-build: what the test app's starter won't take.
#![cfg(feature = "test-build")]
use woke_install::identity::Identity;
use woke_install::layout::Root;

#[test]
fn only_the_test_app_and_versions_with_the_lock() {
    let test = include_str!("../../../packaging/test.json");
    assert!(Identity::read(test.as_bytes()).is_ok());
    for (a, b) in [("woke-poe-trade.native-test", "woke-poe-trade.native"), ("\"data\": \"woke-native-test\"", "\"data\": \"woke-native-spike\""), ("\"was\": []", "\"was\": [\"woke-native-spike\"]"), ("http://127.0.0.1:8765/latest", "https://example.invalid/latest")] {
        assert!(test.contains(a));
        assert!(Identity::read(test.replace(a, b).as_bytes()).is_err(), "{b}");
    }
    // The app before it is the made-up one: nothing of today's real app, by any of its names.
    let over = include_str!("../../../packaging/move.json");
    assert!(Identity::read(over.as_bytes()).is_ok());
    for (a, b) in [
        ("\"entry\": \"woke-native-test-today\"", "\"entry\": \"800d5147-2814-58fe-a1a2-25d40c5ddaf2\""), ("\"cache\": \"woke-native-test-updater\"", "\"cache\": \"woke-poe-trade-updater\""), ("\"data\": \"woke-poe-trade\"", "\"data\": \"awakened-poe-trade\""),
        ("Woke-Native-Test-Setup", "Woke-PoE-Trade-Setup"), ("http://127.0.0.1:8765/move/latest.yml", "https://example.invalid/latest.yml"),
    ] {
        assert!(over.contains(a), "{a}");
        assert!(Identity::read(over.replace(a, b).as_bytes()).is_err(), "{b}");
    }
    assert!(Identity::read(include_bytes!("../../../packaging/today.json")).is_err());
    let exe = std::env::temp_dir().join(format!("woke-lock-{}", std::process::id()));
    std::fs::write(&exe, "an app from before").unwrap();
    assert!(!Root::may_run(&exe));
    std::fs::write(&exe, format!("app {} app", woke_made_up::MARK)).unwrap();
    assert!(Root::may_run(&exe));
    std::fs::remove_file(exe).unwrap();
}
