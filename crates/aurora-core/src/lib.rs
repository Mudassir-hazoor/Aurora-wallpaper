use std::collections::VecDeque;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaybackState {
    Playing,
    Paused,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PauseReason {
    Locked,
    Suspended,
    RemoteSession,
    Fullscreen,
    Covered,
    BatterySaver,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrashGuard {
    recent_crashes: VecDeque<Instant>,
}

impl Default for CrashGuard {
    fn default() -> Self {
        Self {
            recent_crashes: VecDeque::with_capacity(3),
        }
    }
}

impl CrashGuard {
    pub fn record_crash(&mut self, now: Instant) {
        self.recent_crashes
            .retain(|time| now.saturating_duration_since(*time) < Duration::from_secs(600));
        self.recent_crashes.push_back(now);
        while self.recent_crashes.len() > 3 {
            self.recent_crashes.pop_front();
        }
    }

    pub fn safe_mode(&self) -> bool {
        self.recent_crashes.len() >= 3
    }

    pub fn clear(&mut self) {
        self.recent_crashes.clear();
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PausePolicy {
    pub playing: bool,
    pub reasons: PauseReasons,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PauseReasons {
    pub locked: bool,
    pub suspended: bool,
    pub remote_session: bool,
    pub fullscreen: bool,
    pub covered: bool,
    pub battery_saver: bool,
}

impl PauseReasons {
    pub fn any(self) -> bool {
        self.locked
            || self.suspended
            || self.remote_session
            || self.fullscreen
            || self.covered
            || self.battery_saver
    }
}

pub fn playback_state(reasons: PauseReasons) -> PlaybackState {
    if reasons.any() {
        PlaybackState::Paused
    } else {
        PlaybackState::Playing
    }
}

pub fn smooth_step(from: f32, to: f32, progress: f32) -> f32 {
    let progress = progress.clamp(0.0, 1.0);
    let eased = progress * progress * (3.0 - 2.0 * progress);
    from + (to - from) * eased
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safe_mode_after_three_crashes() {
        let now = Instant::now();
        let mut guard = CrashGuard::default();
        guard.record_crash(now);
        guard.record_crash(now + Duration::from_secs(1));
        assert!(!guard.safe_mode());
        guard.record_crash(now + Duration::from_secs(2));
        assert!(guard.safe_mode());
    }

    #[test]
    fn crash_guard_ignores_old_crashes() {
        let now = Instant::now();
        let mut guard = CrashGuard::default();
        guard.record_crash(now);
        guard.record_crash(now + Duration::from_secs(601));
        guard.record_crash(now + Duration::from_secs(602));
        assert!(!guard.safe_mode());
    }

    #[test]
    fn pause_policy_handles_any_reason() {
        let reasons = PauseReasons {
            fullscreen: true,
            ..PauseReasons::default()
        };
        assert_eq!(playback_state(reasons), PlaybackState::Paused);
    }

    #[test]
    fn smooth_step_is_bounded_and_reversible() {
        assert_eq!(smooth_step(10.0, 20.0, -1.0), 10.0);
        assert_eq!(smooth_step(10.0, 20.0, 2.0), 20.0);
        assert_eq!(smooth_step(10.0, 20.0, 0.5), 15.0);
    }
}
