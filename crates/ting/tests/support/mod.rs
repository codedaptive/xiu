mod bounded;
mod bounded_within;
mod call_bound;
mod in_worker;
mod init_repo;
mod remove_scratch;
mod repo;
mod run_held;
mod run_worker;
mod scratch_root;
mod scratch_state;

pub use bounded::bounded;
use bounded_within::bounded_within;
use call_bound::CALL_BOUND;
pub use in_worker::in_worker;
use remove_scratch::remove_scratch;
pub use repo::Repo;
use run_held::run_held;
use run_worker::run_worker;
use scratch_root::scratch_root;
use scratch_state::ScratchState;

#[allow(dead_code, reason = "the shared contract does not check disk hashes")]
pub fn assert_hash(hash: Option<&str>) {
    let hash = hash.expect("missing disk hash");
    assert!(hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)), "invalid hash: {hash}");
}
