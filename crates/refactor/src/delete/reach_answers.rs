// The two Ting answers delete needs, given by the caller so this crate does no I/O and never runs Ting.
use crate::delete::reachability::Reachability;

/// Ting's B2 and B3 answers, implemented by the caller.
pub trait ReachAnswers {
    /// B3: the symbols that `set` being deleted would leave reached by nothing.
    fn orphaned_by(&self, set: &[String]) -> Vec<String>;
    /// B2: who reaches `id`.
    fn reachable(&self, id: &str) -> Reachability;
}
