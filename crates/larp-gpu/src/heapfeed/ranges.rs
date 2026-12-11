//! Walk CPU-owned spans without allocating while the upload lock is held.

pub(super) struct Outside {
    at: usize,
    end: usize,
    skip: usize,
}

impl Outside {
    pub(super) fn new(from: usize, to: usize) -> Self {
        Self {
            at: from,
            end: to,
            skip: 0,
        }
    }

    /// `skip` stays sorted and disjoint for this walk. Borrow it only for
    /// this step so the caller can queue a snapshot before taking the next.
    pub(super) fn next(&mut self, skip: &[(usize, usize)]) -> Option<(usize, usize)> {
        while self.at < self.end {
            let Some(&(a, b)) = skip.get(self.skip) else {
                let from = self.at;
                self.at = self.end;
                return Some((from, self.end));
            };
            if a >= self.end {
                let from = self.at;
                self.at = self.end;
                return Some((from, self.end));
            }
            self.skip += 1;
            let from = self.at;
            self.at = self.at.max(b);
            if a > from {
                return Some((from, a));
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clips_against_byte_ownership_exhaustively() {
        // All subsets of this address space, including adjacent exclusions;
        // compare the emitted spans against an independent byte mask.
        for mask in 0u32..256 {
            let skip: Vec<_> = (0..8)
                .filter(|i| mask & (1 << i) != 0)
                .map(|i| (i, i + 1))
                .collect();
            for from in 0..=9 {
                for to in 0..=9 {
                    let mut spans = Outside::new(from, to);
                    let mut bytes = Vec::new();
                    while let Some((a, b)) = spans.next(&skip) {
                        assert!(a < b && a >= from && b <= to);
                        bytes.extend(a..b);
                    }
                    let expected: Vec<_> = (from..to)
                        .filter(|i| *i >= 8 || mask & (1 << i) == 0)
                        .collect();
                    assert_eq!(bytes, expected, "mask={mask} range={from}..{to}");
                    assert_eq!(spans.next(&skip), None);
                }
            }
        }
    }

    #[test]
    fn preserves_snapshot_order_and_retry_boundary() {
        let skip = [(10, 20), (30, 40)];
        let mut spans = Outside::new(0, 50);
        assert_eq!(spans.next(&skip), Some((0, 10)));
        let retry = spans.next(&skip).unwrap();
        assert_eq!(retry, (20, 30));
        // Upload allocation releases the lock: ownership may change. The
        // caller restarts at the unqueued span with the new exclusions.
        let mut resumed = Outside::new(retry.0, 50);
        assert_eq!(resumed.next(&[(15, 25), (30, 45)]), Some((25, 30)));
        assert_eq!(resumed.next(&[(15, 25), (30, 45)]), Some((45, 50)));
        assert_eq!(resumed.next(&[(15, 25), (30, 45)]), None);
    }

    #[test]
    fn address_limit_does_not_wrap() {
        let mut spans = Outside::new(usize::MAX - 4, usize::MAX);
        let skip = [(usize::MAX - 3, usize::MAX - 1)];
        assert_eq!(spans.next(&skip), Some((usize::MAX - 4, usize::MAX - 3)));
        assert_eq!(spans.next(&skip), Some((usize::MAX - 1, usize::MAX)));
        assert_eq!(spans.next(&skip), None);
    }
}
