//! Offline Gregorian <-> Hijri (Islamic) calendar conversion.
use crate::date::Date;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HijriDate {
    pub y: i32,
    pub m: u8,
    pub d: u8,
}

pub const MONTHS_AR: [&str; 12] = [
    "محرم",
    "صفر",
    "ربيع الأول",
    "ربيع الثاني",
    "جمادى الأولى",
    "جمادى الآخرة",
    "رجب",
    "شعبان",
    "رمضان",
    "شوال",
    "ذو القعدة",
    "ذو الحجة",
];

pub const MONTHS_EN: [&str; 12] = [
    "Muharram",
    "Safar",
    "Rabi' I",
    "Rabi' II",
    "Jumada I",
    "Jumada II",
    "Rajab",
    "Sha'ban",
    "Ramadan",
    "Shawwal",
    "Dhu al-Qi'dah",
    "Dhu al-Hijjah",
];

impl HijriDate {
    /// Converts a Gregorian date to Hijri using the Kuwaiti / tabular Islamic algorithm
    /// with an optional day adjustment (`-2..=2`) to match local moon sighting.
    pub fn from_gregorian(date: Date, offset_days: i32) -> Self {
        let mut jd = date.days() + 2_440_588 + offset_days as i64;
        // Julian Day to Islamic (Kuwaiti algorithm, widely used on Windows/Arab apps).
        let iyear = 10631.0 / 30.0;
        let epochastro = 1_948_084.0;
        let shift1 = 8.01 / 60.0;
        let z = jd as f64 - epochastro;
        let cyc = (z / 10631.0).floor();
        let z = z - 10631.0 * cyc;
        let j = ((z - shift1) / iyear).floor();
        let iy = 30.0 * cyc + j;
        let z = z - (j * iyear + shift1).floor();
        let mut im = ((z + 28.5001) / 29.5).floor();
        if im == 13.0 {
            im = 12.0;
        }
        let id = z - (29.5001 * im - 29.0).floor();
        jd = id.floor() as i64;
        Self {
            y: iy as i32,
            m: (im as i32).clamp(1, 12) as u8,
            d: jd.clamp(1, 30) as u8,
        }
    }

    pub fn month_name(self, arabic: bool) -> &'static str {
        let idx = (self.m.saturating_sub(1) as usize).min(11);
        if arabic {
            MONTHS_AR[idx]
        } else {
            MONTHS_EN[idx]
        }
    }

    pub fn format(self, arabic: bool) -> String {
        if arabic {
            format!("{} {} {} هـ", self.d, self.month_name(true), self.y)
        } else {
            format!("{} {} {} AH", self.d, self.month_name(false), self.y)
        }
    }

    pub fn short(self, arabic: bool) -> String {
        format!("{} {}", self.d, self.month_name(arabic))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_known_dates_reasonably() {
        // 2026-12-26 is around Rajab 1448 AH (16 or 17 Rajab depending on sighting).
        let h = HijriDate::from_gregorian(Date::new(2026, 12, 26), 0);
        assert_eq!(h.y, 1448);
        assert_eq!(h.m, 7);
        assert!((14..=18).contains(&h.d), "got {h:?}");
        assert!(h.format(true).contains("رجب"));
        assert!(h.format(false).contains("Rajab"));
    }

    #[test]
    fn applies_day_offset() {
        let base = HijriDate::from_gregorian(Date::new(2026, 12, 26), 0);
        let next = HijriDate::from_gregorian(Date::new(2026, 12, 26), 1);
        assert!(next.d == base.d + 1 || (base.d >= 29 && next.d == 1));
    }
}
