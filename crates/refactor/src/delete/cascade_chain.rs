// B3's fixpoint from one root: the chain preview reports and apply removes.
use crate::delete::reach_answers::ReachAnswers;

/// Returns the cascade chain from `root`, root first: B3 is asked again with the chain so far until a round adds no
/// new id. Each round appends the answer's new ids in the answer's order, each once; an answer that only repeats ids
/// already in the chain ends the loop.
pub(crate) fn cascade_chain(root: &str, answers: &impl ReachAnswers) -> Vec<String> {
    let mut chain = vec![root.to_string()];
    loop {
        let before = chain.len();
        for id in answers.orphaned_by(&chain) {
            if !chain.contains(&id) {
                chain.push(id);
            }
        }
        if chain.len() == before {
            return chain;
        }
    }
}
