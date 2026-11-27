//! Service entry point; configuration comes only from its administrator.
#[cfg(target_os = "linux")]
fn main() -> anyhow::Result<()> {
    use codetether_task_store_service::{Store, review::CommandReviewer, server};
    use std::path::PathBuf;
    if std::env::args().nth(1).as_deref() == Some("--import") {
        use std::io::Read;
        let uid = std::env::args()
            .nth(2)
            .ok_or_else(|| anyhow::anyhow!("missing UID"))?
            .parse()?;
        let key = std::env::args()
            .nth(3)
            .ok_or_else(|| anyhow::anyhow!("missing journal key"))?;
        let mut input = String::new();
        std::io::stdin()
            .take(16_777_217)
            .read_to_string(&mut input)?;
        anyhow::ensure!(input.len() <= 16_777_216, "import too large");
        unsafe {
            libc::umask(0o077);
        }
        return Store::new("/var/lib/codetether-tasks".into()).import(uid, &key, &input);
    }
    let uid = std::env::var("TASK_STORE_CLIENT_UID")?.parse()?;
    let workspace = PathBuf::from(std::env::var("TASK_STORE_WORKSPACE")?).canonicalize()?;
    let store = PathBuf::from("/var/lib/codetether-tasks");
    // Newly created journals and UID directories are private to this service account.
    unsafe {
        libc::umask(0o077);
    }
    server::serve(
        std::path::Path::new("/run/codetether-tasks/socket"),
        uid,
        Store::new(store.clone()),
        CommandReviewer {
            executable: "/usr/local/libexec/codetether-task-review".into(),
            workspace,
            store,
        },
    )
}
#[cfg(not(target_os = "linux"))]
fn main() -> anyhow::Result<()> {
    anyhow::bail!("the protected task-store service requires Linux")
}
