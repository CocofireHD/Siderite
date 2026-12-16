/// Keep the same lexicographically first chunks as a full sort, but only
/// sort the batch we're saving now. A bounded pass can leave thousands of
/// dirty chunks in the set for subsequent ticks.
pub(super) fn save_batch(keys: &mut Vec<(i32, i32)>, cap: Option<usize>) -> bool {
    let more = cap.is_some_and(|cap| keys.len() > cap);
    if let Some(cap) = cap.filter(|&cap| cap <= keys.len() / 2 && more) {
        if cap > 0 {
            keys.select_nth_unstable(cap);
        }
        keys.truncate(cap);
        keys.sort_unstable();
    } else {
        keys.sort_unstable();
        keys.truncate(cap.unwrap_or(usize::MAX));
    }
    more
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_batch_matches_full_sort_and_preserves_the_more_flag() {
        let keys: Vec<_> = (0..100)
            .rev()
            .map(|n| ((n * 17) % 29 - 14, n - 50))
            .collect();
        for input in [&keys[..], &keys[..0]] {
            let mut sorted = input.to_vec();
            sorted.sort_unstable();
            for cap in [None, Some(0), Some(1), Some(27), Some(100), Some(101)] {
                let mut actual = input.to_vec();
                let limit = cap.unwrap_or(usize::MAX);
                assert_eq!(save_batch(&mut actual, cap), input.len() > limit);
                assert_eq!(actual, sorted[..sorted.len().min(limit)]);
            }
        }
    }
}
