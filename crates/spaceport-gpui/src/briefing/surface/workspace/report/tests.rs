// ABOUTME: Keep the factual workspace visible independently of generated context.
// ABOUTME: Unknown states and failures must never inflate completed work.
use super::*;

#[::std::prelude::v1::test]
fn failures_and_unknown_states_are_separate_from_finished_tasks() {
    let counts = Counts::read(
        [
            Attention::Failed,
            Attention::Unknown,
            Attention::Finished,
            Attention::Absent,
            Attention::Working,
            Attention::Offline,
        ]
        .into_iter(),
    );
    assert_eq!(
        (
            counts.failed,
            counts.finished,
            counts.unknown,
            counts.working
        ),
        (1, 1, 3, 1)
    );
}
