//! The submit path's zones in the profiler (builds that are its client,
//! `larp_tracy::ON`; nothing otherwise): the title's queue calls and
//! present, the frame event wait, the layer's places around a submission
//! ([`enter`]), the stages of a submission one after another inside it
//! ([`submission`], [`to`]), and the waits and host calls inside those
//! ([`within`], [`host`]). With `LARP_SLOW_SUBMIT_MS`, the same submit
//! stages also go to the log for calls exceeding that many milliseconds.
//!
//! A place entered is a zone until its guard goes; a stage is a zone from
//! its [`to`] until the next one or the end of the place it is in. A place
//! entered inside a stage is a zone inside the stage's, its own stages end
//! with it, and the stage goes on after it: zones end in the order they
//! began.
//! A reader of the trace finds the frames by "the title's present".

use std::cell::RefCell;
use std::time::{Duration, Instant};
use larp_tracy::Zone;

/// A place or stage that has a zone.
#[derive(Clone, Copy)]
pub(crate) enum Place {
    // `Host::submit`, stage by stage.
    /// Waiting for the submission lock.
    Lock,
    /// `plan_card_order`.
    Plan,
    /// `late_blocked` and the settle or wait it asks for.
    Blocked,
    /// The sweep, with the settle made for it.
    Sweep,
    /// `make_waiting`, `shadow::preparing`.
    Begin,
    /// The one write-watch asking, its rechecks and the settles they ask for.
    AskOnce,
    /// `run_deferred` of each list (with its planned fills' wait).
    Steps,
    /// `prelude` of each list.
    Preludes,
    /// `Batch::flush`.
    Flush,
    /// `ask_once_end`, `take_snapshots`, the settle for card results.
    Snapshots,
    PiecesSend,
    TextureSend,
    SmallSend,
    CardBefore,
    /// The host's `ExecuteCommandLists` of the lists, its `Signal`, the
    /// card clock's signal.
    Execute,
    /// After the send: the ranges the flight declares, until the return.
    After,
    /// A submission that is waited for: from its execute to the return.
    Sync,
    // Outside `Host::submit`.
    /// The title's `ExecuteCommandLists`, outside what is below.
    Queue,
    /// `execute_late` around its submission: joining the line of flights.
    Join,
    /// `execute_late` after the join: the settle or wait it asks for
    /// (fewer than 256 lists in the air; bottom-of-pipe writes).
    Most,
    /// `land`: landed flights' lists reset and kept.
    Land,
    /// `queue::release_held`, outside the submissions it makes.
    Release,
    /// The title's present, outside the above.
    Present,
    /// The title's queue `Signal`.
    Signal,
    /// The title's queue `Wait`.
    Wait,
    /// The frame event wait (`frame::wait`, sleeping to the tick).
    FrameWait,
}

/// A wait or host call inside a place ([`within`]).
#[derive(Clone, Copy)]
pub(crate) enum Kind {
    /// Waiting for flights to land, or for the card.
    Landings,
    /// Waiting for the submission lock outside a submission.
    Lock,
    /// A host call of the layer's own: list resets and closes,
    /// `ExecuteCommandLists`, `UpdateTileMappings`, signals.
    Host,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slow_timing_accumulates_repeated_stages_and_the_final_stage() {
        let start = Instant::now();
        let millis = Duration::from_millis;
        let mut timing = SlowSubmit::new(start, 0, 3, 7);
        timing.advance(Place::Steps, start + millis(2));
        timing.advance(Place::Preludes, start + millis(11));
        timing.advance(Place::Steps, start + millis(14));
        timing.advance(Place::Execute, start + millis(25));
        timing.advance(Place::Execute, start + millis(33));

        assert_eq!(timing.elapsed[Place::Lock as usize], millis(2));
        assert_eq!(timing.elapsed[Place::Steps as usize], millis(20));
        assert_eq!(timing.elapsed[Place::Preludes as usize], millis(3));
        assert_eq!(timing.elapsed[Place::Execute as usize], millis(8));
        assert_eq!(timing.elapsed.iter().sum::<Duration>(), millis(33));
    }
}

thread_local! {
    /// The zone of the stage this thread is in.
    static STAGE: RefCell<Option<Zone>> = const { RefCell::new(None) };
    static SLOW: RefCell<Vec<SlowSubmit>> = const { RefCell::new(Vec::new()) };
}

// `Place` starts with the submission stages, in this order.
const SUBMIT_STAGES: [&str; Place::Queue as usize] = [
    "lock", "plan", "blocked", "sweep", "begin", "write-watch", "steps", "preludes", "flush",
    "snapshots", "pieces-send", "texture-send", "small-send", "card-before", "execute", "after", "sync",
];

fn slow_limit() -> Option<Duration> {
    static LIMIT: std::sync::OnceLock<Option<Duration>> = std::sync::OnceLock::new();
    *LIMIT.get_or_init(|| {
        let ms: u64 = std::env::var("LARP_SLOW_SUBMIT_MS").ok()?.trim().parse().ok()?;
        (ms > 0).then(|| Duration::from_millis(ms))
    })
}

pub(crate) struct QueueCall {
    started: Instant,
    limit: Duration,
    frame: u64,
    lists: u32,
}

/// Times the whole title call, including work outside `Host::submit`.
pub(crate) fn queue_call(lists: u32) -> Option<QueueCall> {
    let limit = slow_limit()?;
    Some(QueueCall { started: Instant::now(), limit, frame: crate::frame::current(), lists })
}

impl Drop for QueueCall {
    fn drop(&mut self) {
        let total = self.started.elapsed();
        if total >= self.limit {
            tracing::info!(frame = self.frame, lists = self.lists,
                "slow ExecuteCommandLists: {:.2} ms total", total.as_secs_f64() * 1000.0);
        }
    }
}

struct SlowSubmit {
    started: Instant,
    since: Instant,
    stage: Place,
    elapsed: [Duration; SUBMIT_STAGES.len()],
    queue: usize,
    lists: usize,
    frame: u64,
}

impl SlowSubmit {
    fn new(now: Instant, queue: usize, lists: usize, frame: u64) -> Self {
        Self { started: now, since: now, stage: Place::Lock, elapsed: [Duration::ZERO; SUBMIT_STAGES.len()], queue, lists, frame }
    }

    fn advance(&mut self, next: Place, now: Instant) {
        self.elapsed[self.stage as usize] += now.duration_since(self.since);
        self.stage = next;
        self.since = now;
    }
}

struct SlowScope {
    limit: Duration,
}

impl SlowScope {
    fn begin(queue: usize, lists: usize) -> Option<Self> {
        let limit = slow_limit()?;
        let timing = SlowSubmit::new(Instant::now(), queue, lists, crate::frame::current());
        SLOW.with(|s| s.borrow_mut().push(timing));
        Some(Self { limit })
    }
}

impl Drop for SlowScope {
    fn drop(&mut self) {
        let now = Instant::now();
        let Some(mut timing) = SLOW.with(|s| s.borrow_mut().pop()) else { return };
        let total = now.duration_since(timing.started);
        if total < self.limit {
            return;
        }
        timing.advance(timing.stage, now);
        let stages = SUBMIT_STAGES.iter().zip(timing.elapsed)
            .filter(|(_, time)| *time >= Duration::from_micros(100))
            .map(|(name, time)| format!("{name}={:.2}", time.as_secs_f64() * 1000.0))
            .collect::<Vec<_>>().join(" ");
        tracing::info!(frame = timing.frame, queue = timing.queue, lists = timing.lists,
            "slow submission: {:.2} ms total; stages in ms: {stages}", total.as_secs_f64() * 1000.0);
    }
}

fn of(place: Place) -> Zone {
    use larp_tracy::location as at;
    if !larp_tracy::connected() {
        return Zone::off();
    }
    Zone::at(match place {
        Place::Lock => at!("submit: the submission lock"),
        Place::Plan => at!("submit: plan_card_order"),
        Place::Blocked => at!("submit: late_blocked"),
        Place::Sweep => at!("submit: sweep"),
        Place::Begin => at!("submit: make_waiting"),
        Place::AskOnce => at!("submit: the write-watch asking"),
        Place::Steps => at!("submit: steps (copies, refreshes, fills)"),
        Place::Preludes => at!("submit: preludes"),
        Place::Flush => at!("submit: flushes"),
        Place::Snapshots => at!("submit: snapshots"),
        Place::PiecesSend => at!("submit: pieces_send"),
        Place::TextureSend => at!("submit: texture_send"),
        Place::SmallSend => at!("submit: small_send"),
        Place::CardBefore => at!("submit: card_before"),
        Place::Execute => at!("submit: execute and signal"),
        Place::After => at!("submit: after the send"),
        Place::Sync => at!("submit: waited-for submission"),
        Place::Queue => at!("the title's ExecuteCommandLists"),
        Place::Join => at!("execute_late: join the line"),
        Place::Most => at!("execute_late: the wait under 256 lists"),
        Place::Land => at!("land: lists reset"),
        Place::Release => at!("release_held"),
        Place::Present => at!("the title's present"),
        Place::Signal => at!("the title's queue Signal"),
        Place::Wait => at!("the title's queue Wait"),
        Place::FrameWait => at!("frame event wait"),
    })
}

/// A place's zone and the stage it interrupts, until the guard goes.
#[must_use]
pub(crate) struct Opened {
    zone: Option<Zone>,
    outer: Option<Zone>,
    _slow: Option<SlowScope>,
}

/// In `place` until the guard goes.
pub(crate) fn enter(place: Place) -> Opened {
    if !larp_tracy::ON {
        return Opened { zone: None, outer: None, _slow: None };
    }
    let zone = of(place);
    let outer = STAGE.with(|s| s.take());
    Opened { zone: Some(zone), outer, _slow: None }
}

/// `Host::submit` until the guard goes: its first stage is the lock.
pub(crate) fn submission(queue: usize, lists: usize) -> Opened {
    let slow = SlowScope::begin(queue, lists);
    if !larp_tracy::ON {
        return Opened { zone: None, outer: None, _slow: slow };
    }
    let zone = larp_tracy::zone!("submission");
    let outer = STAGE.with(|s| s.replace(Some(of(Place::Lock))));
    Opened { zone: Some(zone), outer, _slow: slow }
}

impl Drop for Opened {
    fn drop(&mut self) {
        if !larp_tracy::ON {
            return;
        }
        // Its last stage, then itself, then the stage it interrupted
        // goes on: zones end in the order they began.
        drop(STAGE.with(|s| s.take()));
        drop(self.zone.take());
        let outer = self.outer.take();
        STAGE.with(|s| *s.borrow_mut() = outer);
    }
}

/// The next stage of a submission (or the next part of a place).
pub(crate) fn to(place: Place) {
    if (place as usize) < SUBMIT_STAGES.len() && slow_limit().is_some() {
        SLOW.with(|s| {
            if let Some(timing) = s.borrow_mut().last_mut() {
                timing.advance(place, Instant::now());
            }
        });
    }
    if !larp_tracy::ON {
        return;
    }
    drop(STAGE.with(|s| s.take()));
    let next = of(place);
    STAGE.with(|s| *s.borrow_mut() = Some(next));
}

/// A wait or host call, a zone until it goes.
pub(crate) fn within(kind: Kind) -> Zone {
    use larp_tracy::location as at;
    if !larp_tracy::connected() {
        return Zone::off();
    }
    Zone::at(match kind {
        Kind::Landings => at!("wait: landings or the card"),
        Kind::Lock => at!("wait: the submission lock"),
        Kind::Host => at!("host call"),
    })
}

/// `f`, a host call of the layer's own ([`Kind::Host`]).
pub(crate) fn host<R>(f: impl FnOnce() -> R) -> R {
    let _host = within(Kind::Host);
    f()
}
