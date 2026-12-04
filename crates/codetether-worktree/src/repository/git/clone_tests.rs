//! Clone storage regressions against a real Git upload-pack fixture.
use super::{
    git_clone_repo, refresh_existing_clone,
    test_repository::{git, history},
};

#[tokio::test]
async fn clone_omits_historical_blobs_without_losing_ancestry() {
    let dir = tempfile::tempdir().unwrap();
    let remote = dir.path().join("remote");
    let blob = history(&remote);
    let checkout = dir.path().join("checkout");
    git_clone_repo(
        &checkout,
        &dir.path().join("unused-helper"),
        "main",
        &format!("file://{}", remote.display()),
    )
    .await
    .unwrap();
    assert_eq!(
        std::fs::read_to_string(checkout.join("current")).unwrap(),
        "current checkout\n"
    );
    assert_eq!(git(&checkout, &["rev-list", "--count", "HEAD"]), "2");
    let objects = git(
        &checkout,
        &["rev-list", "--objects", "--all", "--missing=print"],
    );
    assert!(
        objects.lines().any(|line| line == format!("?{blob}")),
        "clone downloaded an unnecessary historical blob"
    );
    assert_eq!(
        git(
            &checkout,
            &["config", "--get", "remote.origin.partialclonefilter"]
        ),
        "blob:none"
    );
    std::fs::write(remote.join("current"), "next checkout\n").unwrap();
    git(&remote, &["add", "."]);
    git(&remote, &["commit", "-m", "advance"]);
    refresh_existing_clone(&checkout, "main").await.unwrap();
    assert_eq!(
        std::fs::read_to_string(checkout.join("current")).unwrap(),
        "next checkout\n"
    );
    assert_eq!(git(&checkout, &["rev-list", "--count", "HEAD"]), "3");
}
