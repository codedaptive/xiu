// codechi:test rit
mod support;
use support::Repo;

#[test]
fn contract_live() {
    support::in_worker(contract_live_body);
}

fn contract_live_body() {
    let repo = Repo::with("ting-contract", ting::CONTRACT_REPO);
    let root = repo.0.clone();
    support::bounded("ccting ting_contract (LiveTing, ting-contract)", move || {
        ting::ting_contract(&ting::LiveTing, &root)
    });
}
