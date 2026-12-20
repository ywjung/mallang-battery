use crate::battery::{Battery, ChargeState, Level};

/// 이 잔량부터 "기분 좋아요".
pub const HAPPY_FROM: u8 = 60;
/// 이 잔량부터 "아직 괜찮아요". 그 아래는 "배고파요".
pub const OKAY_FROM: u8 = 20;

/// 배터리 상태에서 나오는 캐릭터의 기분. 표정과 문구가 여기서 정해진다.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Mood {
    Hungry,
    Okay,
    Happy,
    Charging,
    Full,
}

impl Mood {
    pub fn of(battery: Battery) -> Mood {
        match battery.state {
            ChargeState::Full => Mood::Full,
            // 기기가 100%에서도 잠깐 "충전 중"이라고 알려 줄 때가 있다.
            ChargeState::Charging if battery.level == Level::FULL => Mood::Full,
            ChargeState::Charging => Mood::Charging,
            ChargeState::Unplugged => match battery.level.percent() {
                p if p >= HAPPY_FROM => Mood::Happy,
                p if p >= OKAY_FROM => Mood::Okay,
                _ => Mood::Hungry,
            },
        }
    }

    pub fn message(self) -> &'static str {
        match self {
            Mood::Hungry => "배고파요, 충전해 주세요",
            Mood::Okay => "아직 괜찮아요",
            Mood::Happy => "기분 좋아요",
            Mood::Charging => "냠냠, 충전 중이에요",
            Mood::Full => "배불러요, 가득 찼어요",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unplugged(percent: u8) -> Mood {
        Mood::of(Battery::new(Level::new(percent), false))
    }

    fn plugged(percent: u8) -> Mood {
        Mood::of(Battery::new(Level::new(percent), true))
    }

    #[test]
    fn unplugged_mood_follows_thresholds() {
        assert_eq!(unplugged(0), Mood::Hungry);
        assert_eq!(unplugged(19), Mood::Hungry);
        assert_eq!(unplugged(20), Mood::Okay);
        assert_eq!(unplugged(59), Mood::Okay);
        assert_eq!(unplugged(60), Mood::Happy);
        assert_eq!(unplugged(100), Mood::Happy);
    }

    #[test]
    fn plugged_mood_ignores_thresholds() {
        assert_eq!(plugged(0), Mood::Charging);
        assert_eq!(plugged(5), Mood::Charging);
        assert_eq!(plugged(99), Mood::Charging);
        assert_eq!(plugged(100), Mood::Full);
    }

    #[test]
    fn charging_at_100_counts_as_full() {
        let battery = Battery { level: Level::FULL, state: ChargeState::Charging };
        assert_eq!(Mood::of(battery), Mood::Full);
    }

    #[test]
    fn full_state_is_full_at_any_level() {
        let battery = Battery { level: Level::new(97), state: ChargeState::Full };
        assert_eq!(Mood::of(battery), Mood::Full);
    }

    #[test]
    fn every_mood_has_its_own_message() {
        let moods = [Mood::Hungry, Mood::Okay, Mood::Happy, Mood::Charging, Mood::Full];
        for (i, a) in moods.iter().enumerate() {
            assert!(!a.message().is_empty());
            for b in &moods[i + 1..] {
                assert_ne!(a.message(), b.message());
            }
        }
    }
}
