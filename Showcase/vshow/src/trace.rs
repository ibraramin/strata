//! The bounded trace ring behind `vshow_trace_ptr`/`vshow_trace_len`.
//!
//! `vrun --trace` writes one line per machine step; the browser cannot afford to format (or ship)
//! 100 M+ lines, so the exhibit keeps the most recent [`TRACE_CAP`] raw entries and formats them
//! only when the page asks. The line format is byte-identical to `vrun`'s trace column layout.

/// Number of recent steps kept for the trace pane.
pub const TRACE_CAP: usize = 32;

/// One recorded step: the numbers `vrun --trace` prints, unformatted.
#[derive(Clone, Copy, Debug, Default)]
pub struct TraceEntry {
    /// Run-local step number (1-based, matching `vrun`'s trace counter).
    pub steps: u64,
    /// PC before the step.
    pub pc: u32,
    /// Fetched word at `pc`, or `None` when the fetch failed (`vrun` prints `----------`).
    pub word: Option<u32>,
    /// PC after the step.
    pub next: u32,
    /// `vrun`'s trace tag (`exec`, `trap`, `irq`, …).
    pub tag: &'static str,
}

/// A fixed-size ring of the last [`TRACE_CAP`] steps.
#[derive(Clone, Debug)]
pub struct Trace {
    entries: [TraceEntry; TRACE_CAP],
    head: usize,
    len: usize,
}

impl Trace {
    /// Creates an empty ring.
    pub fn new() -> Self {
        Self {
            entries: [TraceEntry::default(); TRACE_CAP],
            head: 0,
            len: 0,
        }
    }

    /// Records one step, evicting the oldest entry once the ring is full.
    pub fn push(&mut self, entry: TraceEntry) {
        self.entries[self.head] = entry;
        self.head = (self.head + 1) % TRACE_CAP;
        if self.len < TRACE_CAP {
            self.len += 1;
        }
    }

    /// Iterates oldest → newest.
    pub fn iter(&self) -> impl Iterator<Item = &TraceEntry> {
        let start = (self.head + TRACE_CAP - self.len) % TRACE_CAP;
        (0..self.len).map(move |offset| &self.entries[(start + offset) % TRACE_CAP])
    }
}

impl Default for Trace {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(steps: u64) -> TraceEntry {
        TraceEntry {
            steps,
            ..TraceEntry::default()
        }
    }

    #[test]
    fn the_ring_keeps_the_most_recent_entries_in_order() {
        let mut trace = Trace::new();
        for step in 1..=(TRACE_CAP as u64 + 3) {
            trace.push(entry(step));
        }
        let steps: Vec<u64> = trace.iter().map(|entry| entry.steps).collect();
        assert_eq!(steps.len(), TRACE_CAP);
        assert_eq!(steps.first().copied(), Some(4));
        assert_eq!(steps.last().copied(), Some(TRACE_CAP as u64 + 3));
    }

    #[test]
    fn a_partial_ring_starts_at_the_first_entry() {
        let mut trace = Trace::new();
        trace.push(entry(1));
        trace.push(entry(2));
        let steps: Vec<u64> = trace.iter().map(|entry| entry.steps).collect();
        assert_eq!(steps, vec![1, 2]);
    }
}
