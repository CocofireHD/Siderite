use std::collections::VecDeque;

/// Server updates can be much further apart than 50 ms. Give terrain
/// workers enough work to cover that gap, with at most eight normal
/// batches in flight. A slow update alone must not trigger a burst of
/// installs. Grow the budget only for work already in the pipeline.
pub(super) fn server_limits(
    avg_ms: f64,
    workers: usize,
    waiting: usize,
    finishing: usize,
) -> (usize, usize) {
    if avg_ms <= 38.0 {
        return (usize::MAX, workers);
    }
    let slots = (avg_ms / 50.0).clamp(1.0, 8.0);
    let lanes = (workers as f64 * slots).ceil() as usize;
    let base = if avg_ms > 48.0 {
        ((avg_ms / 12.5).round() as usize).clamp(4, 32)
    } else if avg_ms > 42.0 {
        12
    } else {
        32
    };
    // Keep both the existing normal batch ceiling and the amount of
    // work a worker pool can feed in mind when draining a backlog.
    let ceiling = ((32.0 * slots).ceil() as usize)
        .min(lanes.saturating_mul(2))
        .max(base);
    // Reserve room for the previous submission. Otherwise a batch that
    // clears the ready queue immediately loses its installation budget
    // and sits through another tick. Both stages still share the ceiling.
    let updates = (4.0 / slots).ceil() as usize;
    (
        base.saturating_add(waiting.div_ceil(updates.max(1)))
            .max(finishing)
            .min(ceiling),
        lanes,
    )
}

/// Take completed results in order, spending the update's budget only on
/// finished columns. Other results (e.g. saves and lighting) must keep flowing.
/// The retained FIFO isn't walked or copied on every overloaded update.
pub(super) fn next_result<T>(
    backlog: &mut VecDeque<T>,
    remaining: &mut usize,
    mut incoming: impl Iterator<Item = T>,
    is_column: impl Fn(&T) -> bool,
) -> Option<T> {
    if *remaining != 0
        && let Some(result) = backlog.pop_front()
    {
        *remaining -= 1;
        return Some(result);
    }
    for result in &mut incoming {
        if !is_column(&result) {
            return Some(result);
        }
        if *remaining != 0 {
            *remaining -= 1;
            return Some(result);
        }
        backlog.push_back(result);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, PartialEq, Eq)]
    enum Completion {
        Column(u32),
        Other,
    }
    use Completion::*;

    #[test]
    fn spaced_updates_keep_workers_fed_and_drain_ready_columns_in_bounded_batches() {
        // A 150 ms tick leaves room for three normal worker batches.
        // Without any backlog the admission pace remains 80 columns/s.
        assert_eq!(server_limits(150.0, 8, 0, 0), (12, 24));
        // A drained queue must not stall the 36 jobs just submitted.
        assert_eq!(server_limits(150.0, 8, 0, 36), (36, 24));
        let mut waiting = 80;
        for _ in 0..10 {
            let (limit, _) = server_limits(150.0, 8, waiting, 0);
            waiting = (waiting + 12).saturating_sub(limit);
        }
        assert!(waiting < 5);
        // Even when updates are far apart, bound the effect of one spike.
        assert_eq!(server_limits(300.0, 8, 60, 0), (84, 48));
        assert_eq!(server_limits(2000.0, 8, usize::MAX, usize::MAX), (128, 64));
        assert_eq!(server_limits(30.0, 8, 0, 0), (usize::MAX, 8));
    }

    #[test]
    fn burst_is_paced_across_updates_without_stalling_other_results() {
        let mut backlog = VecDeque::new();
        // What was waiting before this update, then what the workers returned.
        let mut incoming = (0..100)
            .map(Column)
            .chain(std::iter::once(Other))
            .chain((100..128).map(Column));
        let is_column = |r: &Completion| matches!(r, Column(_));
        let mut budget = 4;
        let mut take = || next_result(&mut backlog, &mut budget, &mut incoming, is_column);
        for id in 0..4 {
            assert_eq!(take(), Some(Column(id)));
        }
        assert_eq!(take(), Some(Other));
        assert_eq!(take(), None);
        assert_eq!(backlog.len(), 124);

        let mut incoming = [Column(128), Other].into_iter();
        for first in (4..128).step_by(4) {
            let mut budget = 4;
            let mut take = || next_result(&mut backlog, &mut budget, &mut incoming, is_column);
            for id in first..first + 4 {
                assert_eq!(take(), Some(Column(id)));
            }
            if first == 4 {
                assert_eq!(take(), Some(Other));
            }
            assert_eq!(take(), None);
        }
        assert_eq!(backlog, [Column(128)]);
        let mut budget = usize::MAX;
        assert_eq!(
            next_result(
                &mut backlog,
                &mut budget,
                [Column(129)].into_iter(),
                is_column
            ),
            Some(Column(128))
        );
        assert!(backlog.is_empty());
    }
}
