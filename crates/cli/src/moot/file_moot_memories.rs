use super::{moot_args, MootRunner};
use std::path::Path;
use std::time::Instant;

pub fn file_moot_memories(
    memories: &[String],
    root_id: &str,
    program: &Path,
    runner: &mut dyn MootRunner,
    deadline: Instant,
    now: &dyn Fn() -> Instant,
) {
    for memory in memories {
        if now() >= deadline {
            break;
        }
        runner.run(program, &moot_args(memory, root_id), deadline);
    }
}
