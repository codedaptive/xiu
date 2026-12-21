// codechi:test zit
mod support;
use support::Repo;

#[test]
fn contract_live() {
    let repo = Repo::with("ting-contract", ting::CONTRACT_REPO);
    let root = repo.0.clone();
    support::bounded("ccting ting_contract (LiveTing, ting-contract)", move || {
        ting::ting_contract(&ting::LiveTing, &root)
    })
    .unwrap_or_else(|m| panic!("{m}"));
}
