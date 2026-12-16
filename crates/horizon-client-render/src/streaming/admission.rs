use std::collections::VecDeque;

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
