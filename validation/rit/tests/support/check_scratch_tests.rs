use super::check_scratch::check_scratch;

#[test]
fn scratch_scope_refuses_outside_paths_and_links() {
    let container = std::env::temp_dir().join(format!("xiu-rit-guard-{}", std::process::id()));
    std::fs::create_dir(&container).unwrap();
    let container = container.canonicalize().unwrap();
    let root = container.join("scratch");
    let outside = container.join("scratch-other");
    std::fs::create_dir(&root).unwrap();
    std::fs::create_dir(root.join("repo")).unwrap();
    std::fs::create_dir(&outside).unwrap();
    std::fs::write(outside.join("keep"), b"outside scratch stays intact").unwrap();

    for (path, allowed) in [
        (root.clone(), true),
        (root.join("repo"), true),
        (outside.clone(), false),
        (container.clone(), false),
        (root.join("../scratch-other"), false),
    ] {
        assert_eq!(check_scratch(&root, &path).is_ok(), allowed, "{}", path.display());
    }

    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&outside, root.join("linked")).unwrap();
        assert!(check_scratch(&root, &root.join("linked")).is_err());
        assert!(check_scratch(&root, &root).is_err());
        assert!(check_scratch(&root.join("linked"), &root.join("linked")).is_err());
        assert_eq!(std::fs::read(outside.join("keep")).unwrap(), b"outside scratch stays intact");
        std::fs::remove_file(root.join("linked")).unwrap();
    }

    assert_eq!(std::fs::read(outside.join("keep")).unwrap(), b"outside scratch stays intact");
    std::fs::remove_dir_all(&container).unwrap();
}
