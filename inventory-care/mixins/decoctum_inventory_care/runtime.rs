// SPDX-License-Identifier: MIT
pub const ID: &str = "decoctum_inventory_care";
pub const VERSION: &str = "0.1.0";
pub const NAME: &str = "Inventory Care";
pub const DESCRIPTION: &str = "Warns before held tools and equipped armor break. Does not move or replace items.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Config {
    pub shown: bool,
    pub threshold: u32,
}
impl Config {
    pub fn read(shown: Option<&str>, threshold: Option<&str>) -> Self {
        Self { shown: shown != Some("false"), threshold: threshold.and_then(|s| s.parse().ok()).filter(|n| [5, 10, 20].contains(n)).unwrap_or(10) }
    }
    pub fn next_threshold(self) -> u32 {
        match self.threshold { 5 => 10, 10 => 20, _ => 5 }
    }
}

pub fn remaining(damage: u32, maximum: u32, threshold: u32) -> Option<u32> {
    if maximum == 0 || damage == 0 {
        return None;
    }
    let left = maximum.saturating_sub(damage);
    (u64::from(left) * 100 <= u64::from(maximum) * u64::from(threshold.min(100))).then_some(left)
}

thread_local! { static CONFIG: std::cell::Cell<Option<Config>> = const { std::cell::Cell::new(None) }; }
pub fn config(load: impl FnOnce() -> (Option<String>, Option<String>)) -> Config {
    CONFIG.with(|cell| {
        let config = cell.get().unwrap_or_else(|| {
            let (shown, threshold) = load();
            Config::read(shown.as_deref(), threshold.as_deref())
        });
        cell.set(Some(config));
        config
    })
}
pub fn set_config(config: Config) { CONFIG.with(|cell| cell.set(Some(config))); }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inclusive_threshold_and_only_damageable_items() {
        assert_eq!(remaining(90, 100, 10), Some(10));
        assert_eq!(remaining(89, 100, 10), None);
        assert_eq!(remaining(0, 0, 10), None);
        assert_eq!(remaining(0, 100, 10), None);
        assert_eq!(remaining(101, 100, 10), Some(0));
        assert_eq!(remaining(u32::MAX, u32::MAX, 20), Some(0));
        assert_eq!(remaining(1, u32::MAX, 20), None);
    }
    #[test]
    fn malformed_config_is_safe_and_threshold_cycles() {
        assert_eq!(Config::read(None, None), Config { shown: true, threshold: 10 });
        assert!(!Config::read(Some("false"), Some("20")).shown);
        for text in ["0", "-1", "999", "x"] {
            assert_eq!(Config::read(None, Some(text)).threshold, 10);
        }
        let c = Config::read(None, Some("5"));
        assert_eq!(c.next_threshold(), 10);
        assert_eq!(Config { threshold: 10, ..c }.next_threshold(), 20);
        assert_eq!(Config { threshold: 20, ..c }.next_threshold(), 5);
    }
}
