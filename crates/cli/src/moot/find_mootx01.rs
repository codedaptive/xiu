use std::path::PathBuf;

pub fn find_mootx01(env: &dyn Fn(&str) -> Option<String>) -> Option<PathBuf> {
    std::env::split_paths(&env("PATH")?).find_map(|dir| {
        let names = [
            "mootx01",
            #[cfg(windows)]
            "mootx01.exe",
        ];
        names.into_iter().map(|name| dir.join(name)).find(|path| path.is_file())
    })
}
