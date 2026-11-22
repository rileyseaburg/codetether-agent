//! Runs only within the existing isolated profile-test subprocess.
use super::{IdentityConfig, ui};
use crate::identity_setup::finish;

pub(crate) async fn check_confirmation_flow(config: &IdentityConfig) {
    for (answers, created, ok) in [
        ("\n", false, true),
        ("yes\n\n", true, true),
        ("", false, false),
        ("yes\n", true, false),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("customer-identity.toml");
        let result = finish::run(ui(answers), config.clone(), &path, true).await;
        assert_eq!(result.is_ok(), ok);
        assert_eq!(path.exists(), created);
        if created {
            assert_file(&path, config);
        }
    }
}

pub(crate) async fn check_activation(config: &IdentityConfig, success: bool) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("customer-identity.toml");
    let result = finish::run(ui("yes\nyes\n"), config.clone(), &path, true).await;
    assert_eq!(result.is_ok(), success, "{result:?}");
    if !success {
        assert!(result.unwrap_err().to_string().contains("retained"));
    }
    assert_file(&path, config);
}

fn assert_file(path: &std::path::Path, expected: &IdentityConfig) {
    let text = std::fs::read_to_string(path).unwrap();
    let actual: IdentityConfig = toml::from_str(&text).unwrap();
    assert_eq!(
        serde_json::to_value(actual).unwrap(),
        serde_json::to_value(expected).unwrap()
    );
    assert!(!text.contains("fixture-token"));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            std::fs::metadata(path).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }
}
