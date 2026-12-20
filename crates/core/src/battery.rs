/// 배터리 잔량. 항상 0~100 사이의 퍼센트 값이다.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Level(u8);

impl Level {
    pub const EMPTY: Level = Level(0);
    pub const FULL: Level = Level(100);

    /// 100을 넘는 값은 100으로 맞춘다.
    pub fn new(percent: u8) -> Level {
        Level(percent.min(100))
    }

    /// iOS `UIDevice.batteryLevel`처럼 0.0~1.0 비율로 온 값을 받는다.
    /// 범위를 벗어난 값(시뮬레이터가 주는 -1.0, NaN 등)은 `None`.
    pub fn from_fraction(fraction: f32) -> Option<Level> {
        if !(0.0..=1.0).contains(&fraction) {
            return None;
        }
        Some(Level((fraction * 100.0).round() as u8))
    }

    pub fn percent(self) -> u8 {
        self.0
    }

    pub fn fraction(self) -> f32 {
        f32::from(self.0) / 100.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChargeState {
    Unplugged,
    Charging,
    Full,
}

impl ChargeState {
    /// iOS `UIDeviceBatteryState`의 원시 값을 변환한다.
    /// 0(unknown)과 정의되지 않은 값은 `None`.
    pub fn from_device(raw: i64) -> Option<ChargeState> {
        match raw {
            1 => Some(ChargeState::Unplugged),
            2 => Some(ChargeState::Charging),
            3 => Some(ChargeState::Full),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Battery {
    pub level: Level,
    pub state: ChargeState,
}

impl Battery {
    /// 잔량과 "충전기가 꽂혀 있는지"만으로 상태를 만든다.
    /// 꽂혀 있고 100%면 `Full`, 그 외에 꽂혀 있으면 `Charging`.
    pub fn new(level: Level, plugged: bool) -> Battery {
        let state = match (plugged, level) {
            (false, _) => ChargeState::Unplugged,
            (true, Level::FULL) => ChargeState::Full,
            (true, _) => ChargeState::Charging,
        };
        Battery { level, state }
    }

    /// iOS가 주는 원시 값 한 쌍으로 만든다. 둘 중 하나라도 알 수 없으면 `None`.
    pub fn from_device(level: f32, state: i64) -> Option<Battery> {
        Some(Battery {
            level: Level::from_fraction(level)?,
            state: ChargeState::from_device(state)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level_clamps_to_100() {
        assert_eq!(Level::new(0).percent(), 0);
        assert_eq!(Level::new(100).percent(), 100);
        assert_eq!(Level::new(250).percent(), 100);
    }

    #[test]
    fn level_from_fraction_rounds() {
        assert_eq!(Level::from_fraction(0.0), Some(Level::EMPTY));
        assert_eq!(Level::from_fraction(0.5), Some(Level::new(50)));
        assert_eq!(Level::from_fraction(0.724), Some(Level::new(72)));
        assert_eq!(Level::from_fraction(0.995), Some(Level::FULL));
        assert_eq!(Level::from_fraction(1.0), Some(Level::FULL));
    }

    #[test]
    fn level_from_fraction_rejects_unknown() {
        assert_eq!(Level::from_fraction(-1.0), None);
        assert_eq!(Level::from_fraction(1.01), None);
        assert_eq!(Level::from_fraction(f32::NAN), None);
    }

    #[test]
    fn level_fraction_roundtrips() {
        for percent in 0..=100u8 {
            let level = Level::new(percent);
            assert_eq!(Level::from_fraction(level.fraction()), Some(level));
        }
    }

    #[test]
    fn charge_state_from_device() {
        assert_eq!(ChargeState::from_device(0), None);
        assert_eq!(ChargeState::from_device(1), Some(ChargeState::Unplugged));
        assert_eq!(ChargeState::from_device(2), Some(ChargeState::Charging));
        assert_eq!(ChargeState::from_device(3), Some(ChargeState::Full));
        assert_eq!(ChargeState::from_device(4), None);
    }

    #[test]
    fn battery_new_derives_state() {
        assert_eq!(Battery::new(Level::new(40), false).state, ChargeState::Unplugged);
        assert_eq!(Battery::new(Level::FULL, false).state, ChargeState::Unplugged);
        assert_eq!(Battery::new(Level::new(40), true).state, ChargeState::Charging);
        assert_eq!(Battery::new(Level::FULL, true).state, ChargeState::Full);
    }

    #[test]
    fn battery_from_device_needs_both_values() {
        assert_eq!(
            Battery::from_device(0.8, 2),
            Some(Battery { level: Level::new(80), state: ChargeState::Charging })
        );
        assert_eq!(Battery::from_device(-1.0, 2), None);
        assert_eq!(Battery::from_device(0.8, 0), None);
    }
}
