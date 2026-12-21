// codechi:test zit
mod support;
use support::Repo;

#[test]
fn contract_live() {
    let repo = Repo::with("ting-contract", ting::CONTRACT_REPO);
    ting::ting_contract(&ting::LiveTing, &repo.0);
}
