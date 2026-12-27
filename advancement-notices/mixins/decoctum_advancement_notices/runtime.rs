// SPDX-License-Identifier: MIT
use std::collections::VecDeque;

pub const ID: &str = "decoctum_advancement_notices";
pub const NAME: &str = "Advancement Notices";
pub const VERSION: &str = "0.1.0";
pub const DESCRIPTION: &str =
    "Animated advancement plaques with filters and persistent display settings.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Frame {
    Task,
    Goal,
    Challenge,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Config {
    pub shown: bool,
    pub challenges_only: bool,
    pub bottom: bool,
    pub seconds: u64,
    pub sound: bool,
}
impl Config {
    pub fn read(v: [Option<&str>; 5]) -> Self {
        Self {
            shown: v[0] != Some("false"),
            challenges_only: v[1] == Some("true"),
            bottom: v[2] == Some("true"),
            seconds: v[3]
                .and_then(|s| s.parse().ok())
                .filter(|n| [3, 5, 8].contains(n))
                .unwrap_or(5),
            sound: v[4] != Some("false"),
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notice {
    pub id: String,
    pub title: String,
    pub icon: String,
    pub frame: Frame,
}
#[derive(Default)]
pub struct Queue {
    pending: VecDeque<Notice>,
    started: Option<u64>,
}
impl Queue {
    pub fn enqueue(&mut self, notice: Notice) -> bool {
        if self.pending.len() >= 16 || self.pending.iter().any(|n| n.id == notice.id) {
            return false;
        }
        self.pending.push_back(notice);
        true
    }
    pub fn current(&mut self, now: u64, duration: u64) -> Option<(Notice, f32)> {
        self.pending.front()?;
        let start = *self.started.get_or_insert(now);
        let elapsed = now.saturating_sub(start);
        if elapsed >= duration {
            self.pending.pop_front();
            self.started = None;
            return self.current(now, duration);
        }
        let ramp = (elapsed.min(duration.saturating_sub(elapsed)) as f32 / 300.0).clamp(0.0, 1.0);
        let smooth = ramp * ramp * (3.0 - 2.0 * ramp);
        Some((self.pending.front()?.clone(), smooth))
    }
    pub fn clear(&mut self) {
        self.pending.clear();
        self.started = None;
    }
}
thread_local! {
    pub static QUEUE: std::cell::RefCell<Queue> = std::cell::RefCell::new(Queue::default());
    static CONFIG: std::cell::Cell<Option<Config>> = const { std::cell::Cell::new(None) };
    static EPOCH: std::time::Instant = std::time::Instant::now();
}
pub fn now() -> u64 {
    EPOCH.with(|epoch| epoch.elapsed().as_millis().min(u64::MAX as u128) as u64)
}
pub fn config(load: impl FnOnce() -> [Option<String>; 5]) -> Config {
    CONFIG.with(|cell| {
        let c = cell.get().unwrap_or_else(|| {
            let values = load();
            Config::read(values.each_ref().map(|v| v.as_deref()))
        });
        cell.set(Some(c));
        c
    })
}
pub fn set_config(c: Config) {
    CONFIG.with(|cell| cell.set(Some(c)));
}
pub fn fit_text(text: &str, width: f32, measure: impl Fn(&str) -> f32) -> String {
    if measure(text) <= width {
        return text.into();
    }
    if !width.is_finite() || measure("…") > width {
        return String::new();
    }
    let mut clipped: String = text.chars().take(256).collect();
    loop {
        let candidate = format!("{clipped}…");
        if measure(&candidate) <= width {
            return candidate;
        }
        if clipped.pop().is_none() {
            return String::new();
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn notice(id: &str) -> Notice {
        Notice {
            id: id.into(),
            title: id.into(),
            icon: "minecraft:stone".into(),
            frame: Frame::Task,
        }
    }
    #[test]
    fn long_translated_titles_fit_without_splitting_unicode() {
        let measure = |s: &str| s.chars().count() as f32;
        assert_eq!(fit_text("ABC", 3.0, measure), "ABC");
        assert_eq!(fit_text("长的标题测试", 4.0, measure), "长的标…");
        assert_eq!(fit_text("ABC", 0.0, measure), "");
    }
    #[test]
    fn serialized_settings_are_validated() {
        let c = Config::read([
            Some("false"),
            Some("true"),
            Some("true"),
            Some("8"),
            Some("false"),
        ]);
        assert_eq!(
            c,
            Config {
                shown: false,
                challenges_only: true,
                bottom: true,
                seconds: 8,
                sound: false
            }
        );
        for invalid in ["0", "-1", "9999", "nan"] {
            assert_eq!(
                Config::read([None, None, None, Some(invalid), None]).seconds,
                5
            );
        }
    }
    #[test]
    fn duplicate_and_overflow_leave_vanilla_available() {
        let mut q = Queue::default();
        assert!(q.enqueue(notice("first")));
        assert!(!q.enqueue(notice("first")));
        for i in 1..16 {
            assert!(q.enqueue(notice(&i.to_string())));
        }
        assert!(!q.enqueue(notice("overflow")));
    }
    #[test]
    fn queued_notices_receive_full_duration_and_expire_at_boundary() {
        let mut q = Queue::default();
        q.enqueue(notice("a"));
        q.enqueue(notice("b"));
        let (n, visible) = q.current(1000, 5000).unwrap();
        assert_eq!(n.id, "a");
        assert_eq!(visible, 0.0);
        assert_eq!(q.current(1300, 5000).unwrap().1, 1.0);
        assert_eq!(q.current(5700, 5000).unwrap().1, 1.0);
        let (n, visible) = q.current(6000, 5000).unwrap();
        assert_eq!(n.id, "b");
        assert_eq!(visible, 0.0);
        assert_eq!(q.current(11000, 5000), None);
    }
    #[test]
    fn world_exit_clears_pending_notices_and_clock() {
        let mut q = Queue::default();
        q.enqueue(notice("old"));
        q.current(5000, 5000);
        q.clear();
        assert_eq!(q.current(5001, 5000), None);
        q.enqueue(notice("new"));
        assert_eq!(q.current(10000, 5000).unwrap().1, 0.0);
    }
}
