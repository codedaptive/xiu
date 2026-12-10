use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_REPO: AtomicU64 = AtomicU64::new(0);

/// Makes and indexes a throwaway repository; after the check (even a panic), waits for uninit before removing it.
pub fn with_repo(source: &[u8], check: impl FnOnce(&Path)) {
    let repo = std::env::temp_dir().join(format!(
        "xiu-rit-crlf-{}-{}",
        std::process::id(),
        NEXT_REPO.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir(&repo).expect("create a new throwaway repository");
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        std::fs::create_dir(repo.join("src")).unwrap();
        std::fs::write(repo.join("Cargo.toml"),
            "[package]\nname = \"crlf_fixture\"\nversion = \"0.1.0\"\nedition = \"2021\"\n").unwrap();
        std::fs::write(repo.join("src/lib.rs"), source).unwrap();
        for (program, args) in [("git", ["init", "-q"]), ("ccting", ["init", "-y"])] {
            let output = Command::new(program).args(args).arg(&repo).output()
                .unwrap_or_else(|error| panic!("could not run {program}: {error}"));
            assert!(output.status.success(), "{program} init failed: {output:?}");
        }
        check(&repo);
    }));

    // output() waits for ccting's answer. Never delete a repository its daemon has not released.
    let cleanup = Command::new("ccting").args(["uninit", "-f"]).arg(&repo).output()
        .map_err(|error| error.to_string())
        .and_then(|output| {
            if output.status.success() { Ok(()) } else { Err(format!("ccting uninit failed: {output:?}")) }
        })
        .and_then(|()| std::fs::remove_dir_all(&repo).map_err(|error| error.to_string()));
    if let Err(payload) = result {
        if let Err(error) = cleanup {
            eprintln!("teardown also failed for {}: {error}", repo.display());
        }
        std::panic::resume_unwind(payload);
    }
    cleanup.unwrap_or_else(|error| panic!("teardown failed for {}: {error}", repo.display()));
}
