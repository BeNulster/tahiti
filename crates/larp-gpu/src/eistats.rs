//! What the title's indirect executions look like (`LARP_CARD_TIMES`), to
//! judge how many could be sent to the card as fewer calls.
//!
//! The title draws most of a heavy frame with `ExecuteIndirect`: on the
//! console's card a call costs little, on an NVIDIA card each one is a
//! round trip through the front end, and thousands of them a frame keep the
//! card busy at low power. Two calls could be sent as one when nothing
//! changes between them (no call at all, or only root constants, which a
//! command signature can carry) and the second's records follow the first's
//! in the same buffer, with no count read from memory. Counted only while
//! card times are on; the counts go with the card's time report.

use std::cell::Cell;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

thread_local! {
    /// Calls translated on this thread since the last indirect execution:
    /// root constant sets, other calls. `None` outside a run of a list's
    /// recorded calls, where what came before is not known.
    static BETWEEN: Cell<Option<(u32, u32)>> = const { Cell::new(None) };
}

/// Whether the counts are kept (card times on).
#[inline(always)]
pub(crate) fn on() -> bool {
    crate::cardzones::times()
}

/// A run of a list's recorded calls begins on this thread: nothing before
/// it is known.
pub(crate) fn run_begins() {
    BETWEEN.set(Some((1, 1)));
}

/// The run ends: calls outside one are not seen here.
pub(crate) fn run_ends() {
    BETWEEN.set(None);
}

/// A call other than an indirect execution was translated in the run.
#[inline]
pub(crate) fn between(constant: bool) {
    BETWEEN.with(|cell| {
        if let Some((constants, others)) = cell.get() {
            cell.set(Some(if constant {
                (constants.saturating_add(1), others)
            } else {
                (constants, others.saturating_add(1))
            }));
        }
    });
}

/// The calls since the last indirect execution (and starts counting anew),
/// or `None` where they are not known.
fn take() -> Option<(u32, u32)> {
    BETWEEN.with(|cell| {
        let was = cell.get();
        if was.is_some() {
            cell.set(Some((0, 0)));
        }
        was
    })
}

/// An indirect execution, as the next one in the same list compares with it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Last {
    kind: u32,
    stride: u32,
    buffer: usize,
    end: u64,
    counted: bool,
}

const TOTAL: usize = 0;
const RECORDS: usize = 1;
const WITH_COUNT: usize = 2;
const MAX_ONE: usize = 3;
const MAX_SMALL: usize = 4;
const MAX_MID: usize = 5;
const MAX_BIG: usize = 6;
const KIND_DRAW: usize = 7;
const KIND_INDEXED: usize = 8;
const KIND_DISPATCH: usize = 9;
const KIND_MESH: usize = 10;
const ADJACENT: usize = 11;
const MERGEABLE: usize = 12;
const CONSTANTS_ONLY: usize = 13;
const MERGEABLE_BUT_CONSTANTS: usize = 14;
const FOLLOWING: usize = 15;
const UNKNOWN: usize = 16;
const COUNTS: usize = 17;

static C: [AtomicU64; COUNTS] = [const { AtomicU64::new(0) }; COUNTS];

/// One indirect execution of `kind` (PC numbering: 0 draw, 1 indexed, 2
/// dispatch, 10 mesh), `max` records of `stride` bytes at title address
/// `arguments` in the host copy `buffer`, its count read from memory or
/// not; `last` is the list's previous one, and becomes this one.
pub(crate) fn note(last: &mut Option<Last>, (kind, stride, max): (u32, u32, u32), arguments: u64, buffer: usize, counted: bool) {
    let add = |i: usize, n: u64| {
        C[i].fetch_add(n, Relaxed);
    };
    add(TOTAL, 1);
    add(RECORDS, u64::from(max));
    if counted {
        add(WITH_COUNT, 1);
    }
    add(
        match max {
            0 | 1 => MAX_ONE,
            2..=8 => MAX_SMALL,
            9..=64 => MAX_MID,
            _ => MAX_BIG,
        },
        1,
    );
    add(
        match kind {
            0 => KIND_DRAW,
            1 => KIND_INDEXED,
            2 => KIND_DISPATCH,
            _ => KIND_MESH,
        },
        1,
    );
    let this = Last { kind, stride, buffer, end: arguments + u64::from(stride) * u64::from(max.max(1)), counted };
    let follows = last.is_some_and(|l| {
        l.kind == kind && l.stride == stride && l.buffer == buffer && l.end == arguments && !l.counted && !counted
    });
    if follows {
        add(FOLLOWING, 1);
    }
    match take() {
        None => add(UNKNOWN, 1),
        Some((0, 0)) if last.is_some() => {
            add(ADJACENT, 1);
            if follows {
                add(MERGEABLE, 1);
            }
        }
        Some((constants, 0)) if constants > 0 && last.is_some() => {
            add(CONSTANTS_ONLY, 1);
            if follows {
                add(MERGEABLE_BUT_CONSTANTS, 1);
            }
        }
        Some(_) => {}
    }
    *last = Some(this);
}

/// The counts since the last report, per frame over `frames` frames (with
/// the card's time report).
pub(crate) fn report(frames: f64) {
    let v: Vec<f64> = C.iter().map(|c| c.swap(0, Relaxed) as f64 / frames.max(1.0)).collect();
    if v[TOTAL] == 0.0 {
        return;
    }
    tracing::info!(
        "indirect executions (LARP_CARD_TIMES), per frame over {frames:.0} frames: {:.0} calls of {:.0} records, {:.0} \
         with a count read from memory; max records 1: {:.0}, 2-8: {:.0}, 9-64: {:.0}, more: {:.0}; draws {:.0}, \
         indexed {:.0}, dispatches {:.0}, mesh {:.0}; right after the list's previous one with no call between {:.0}, \
         of them could be one call with it (same signature, records right after its records, no counts) {:.0}; with only \
         root constants between {:.0}, of them could be one call but for the constants {:.0}; records right after the \
         previous one's whatever came between {:.0}; first of a run or outside one {:.0}",
        v[TOTAL],
        v[RECORDS],
        v[WITH_COUNT],
        v[MAX_ONE],
        v[MAX_SMALL],
        v[MAX_MID],
        v[MAX_BIG],
        v[KIND_DRAW],
        v[KIND_INDEXED],
        v[KIND_DISPATCH],
        v[KIND_MESH],
        v[ADJACENT],
        v[MERGEABLE],
        v[CONSTANTS_ONLY],
        v[MERGEABLE_BUT_CONSTANTS],
        v[FOLLOWING],
        v[UNKNOWN],
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neighbours_are_told_apart_by_what_came_between() {
        let mut last = None;
        run_begins();
        // A first call (after an unknown start), then one right after it with
        // the records next to its own: one call could carry both.
        note(&mut last, (1, 20, 4), 0x1000, 7, false);
        note(&mut last, (1, 20, 2), 0x1000 + 80, 7, false);
        // Root constants between, records next to the last ones.
        between(true);
        note(&mut last, (1, 20, 1), 0x1000 + 120, 7, false);
        // Another call between: not neighbours.
        between(false);
        note(&mut last, (1, 20, 1), 0x1000 + 140, 7, false);
        // A count read from memory never merges.
        note(&mut last, (1, 20, 1), 0x1000 + 160, 7, true);
        run_ends();
        let take = |i: usize| C[i].swap(0, Relaxed);
        assert_eq!(take(TOTAL), 5);
        assert_eq!(take(ADJACENT), 2);
        assert_eq!(take(MERGEABLE), 1);
        assert_eq!(take(CONSTANTS_ONLY), 1);
        assert_eq!(take(MERGEABLE_BUT_CONSTANTS), 1);
        assert_eq!(take(FOLLOWING), 3);
        for c in &C {
            c.store(0, Relaxed);
        }
    }
}

/// A run of a list's recorded calls on this thread, while the counts are
/// kept: [`run_begins`] now, [`run_ends`] when dropped.
pub(crate) struct Run;

impl Run {
    pub(crate) fn begin() -> Option<Run> {
        on().then(|| {
            run_begins();
            Run
        })
    }
}

impl Drop for Run {
    fn drop(&mut self) {
        run_ends();
    }
}
