// codechi:test zut
use crate::TingClient;
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use ting::{
    ChangedAnswer, ImportsAnswer, InlineCheckLookup, Lookup, ModulePathAnswer, OrphanedByAnswer, ParseCheckAnswer,
    Part, ReachableAnswer, ReferencesAnswer, SymbolAnswer, SymbolsInAnswer, TingError,
};

#[derive(Default)]
struct RecordingTing {
    parts: RefCell<Vec<Part>>,
    symbols: RefCell<Vec<(PathBuf, String)>>,
    parse_checks: RefCell<Vec<(PathBuf, String, Vec<u8>)>>,
    changed: RefCell<Vec<(PathBuf, Vec<String>)>>,
}

impl ting::Ting for RecordingTing {
    fn answers(&self, part: Part) -> bool {
        self.parts.borrow_mut().push(part);
        part == Part::C
    }

    fn symbol(&self, repo: &Path, id_or_name: &str) -> Result<SymbolAnswer, TingError> {
        self.symbols.borrow_mut().push((repo.to_path_buf(), id_or_name.to_string()));
        Ok(SymbolAnswer::NotFound { message: "canned symbol".into() })
    }

    fn symbols_in(&self, _: &Path, _: &str) -> Result<SymbolsInAnswer, TingError> {
        unimplemented!()
    }

    fn parse_check(&self, repo: &Path, path: &str, content: &[u8]) -> Result<ParseCheckAnswer, TingError> {
        self.parse_checks.borrow_mut().push((repo.to_path_buf(), path.to_string(), content.to_vec()));
        Ok(ParseCheckAnswer::Unsupported { reason: "canned parse".into() })
    }

    fn changed(&self, repo: &Path, paths: &[&str]) -> Result<ChangedAnswer, TingError> {
        self.changed.borrow_mut().push((repo.to_path_buf(), paths.iter().map(|p| p.to_string()).collect()));
        Ok(ChangedAnswer { accepted: vec!["canned.rs".into()], refused: vec![] })
    }

    fn references(&self, _: &Path, _: &str) -> Result<Lookup<ReferencesAnswer>, TingError> {
        unimplemented!()
    }

    fn reachable(&self, _: &Path, _: &str) -> Result<Lookup<ReachableAnswer>, TingError> {
        unimplemented!()
    }

    fn orphaned_by(&self, _: &Path, _: &[&str]) -> Result<Lookup<OrphanedByAnswer>, TingError> {
        unimplemented!()
    }

    fn module_path(&self, _: &Path, _: &str, _: &str) -> Result<ModulePathAnswer, TingError> {
        unimplemented!()
    }

    fn imports(&self, _: &Path, _: &str) -> Result<ImportsAnswer, TingError> {
        unimplemented!()
    }

    fn inline_check(&self, _: &Path, _: &str) -> Result<InlineCheckLookup, TingError> {
        unimplemented!()
    }
}

#[test]
fn forwards_each_method_to_ting() {
    let ting = RecordingTing::default();

    assert!(TingClient::answers(&ting, Part::C));
    assert!(!TingClient::answers(&ting, Part::B));
    assert_eq!(*ting.parts.borrow(), vec![Part::C, Part::B]);

    let symbol = TingClient::symbol(&ting, Path::new("/repo-sym"), "pkg::name");
    assert_eq!(symbol, Ok(SymbolAnswer::NotFound { message: "canned symbol".into() }));
    assert_eq!(*ting.symbols.borrow(), vec![(PathBuf::from("/repo-sym"), "pkg::name".to_string())]);

    let parse = TingClient::parse_check(&ting, Path::new("/repo-parse"), "src/b.rs", b"fn b() {}");
    assert_eq!(parse, Ok(ParseCheckAnswer::Unsupported { reason: "canned parse".into() }));
    assert_eq!(
        *ting.parse_checks.borrow(),
        vec![(PathBuf::from("/repo-parse"), "src/b.rs".to_string(), b"fn b() {}".to_vec())]
    );

    let changed = TingClient::changed(&ting, Path::new("/repo-changed"), &["a.rs", "c.rs"]);
    assert_eq!(changed, Ok(ChangedAnswer { accepted: vec!["canned.rs".into()], refused: vec![] }));
    assert_eq!(
        *ting.changed.borrow(),
        vec![(PathBuf::from("/repo-changed"), vec!["a.rs".to_string(), "c.rs".to_string()])]
    );
}
