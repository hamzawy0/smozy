//! Periodic short Dhikr (remembrance) reminders for the notification pill.

pub const DEFAULT_DHIKR: &[&str] = &[
    "سبحان الله وبحمده، سبحان الله العظيم",
    "الحمد لله رب العالمين",
    "لا إله إلا الله وحده لا شريك له",
    "الله أكبر كبيرا والحمد لله كثيرا",
    "أستغفر الله العظيم وأتوب إليه",
    "لا حول ولا قوة إلا بالله العلي العظيم",
    "اللهم صل وسلم على نبينا محمد",
    "سبحان الله والحمد لله ولا إله إلا الله والله أكبر",
    "حسبي الله لا إله إلا هو عليه توكلت",
    "يا حي يا قيوم برحمتك أستغيث",
];

/// Returns the active dhikr string if `local_now` falls inside the periodic popup window.
pub fn active<'a>(local_now: i64, interval_minutes: u32, duration_seconds: u32, custom: &'a [String]) -> Option<(&'a str, f32)> {
    let list_len = if custom.is_empty() { DEFAULT_DHIKR.len() } else { custom.len() };
    if list_len == 0 {
        return None;
    }
    let interval = (interval_minutes.max(1) as i64) * 60;
    let duration = (duration_seconds.clamp(3, 120) as i64).min(interval);
    let slot = local_now.div_euclid(interval);
    let phase = local_now.rem_euclid(interval);
    if phase >= duration {
        return None;
    }
    let idx = slot.rem_euclid(list_len as i64) as usize;
    let text = if custom.is_empty() {
        DEFAULT_DHIKR[idx]
    } else {
        custom[idx].as_str()
    };
    let progress = phase as f32 / duration.max(1) as f32;
    Some((text, progress))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shows_inside_duration_window_and_rotates() {
        let custom = vec![];
        let a = active(0, 10, 12, &custom);
        assert!(a.is_some());
        assert_eq!(a.unwrap().0, DEFAULT_DHIKR[0]);
        assert!(active(12, 10, 12, &custom).is_none());
        let b = active(600, 10, 12, &custom);
        assert_eq!(b.unwrap().0, DEFAULT_DHIKR[1]);
    }
}
