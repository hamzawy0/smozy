//! Offline astronomical prayer time calculation (Fajr, Sunrise, Dhuhr, Asr, Maghrib, Isha).
use crate::date::{minutes, Date, DAY};
use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Method {
    #[default]
    Egypt,
    UmmAlQura,
    Mwl,
    Karachi,
    Isna,
}

impl Method {
    pub const ALL: &'static [Method] = &[Method::Egypt, Method::UmmAlQura, Method::Mwl, Method::Karachi, Method::Isna];

    /// `(fajr_angle, isha_angle_or_none, isha_fixed_minutes_after_maghrib)`.
    fn params(self) -> (f64, Option<f64>, Option<f64>) {
        match self {
            Method::Egypt => (19.5, Some(17.5), None),
            Method::UmmAlQura => (18.5, None, Some(90.0)),
            Method::Mwl => (18.0, Some(17.0), None),
            Method::Karachi => (18.0, Some(18.0), None),
            Method::Isna => (15.0, Some(15.0), None),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Method::Egypt => "مصر (Egyptian)",
            Method::UmmAlQura => "أم القرى (Umm al-Qura)",
            Method::Mwl => "رابطة العالم الإسلامي (MWL)",
            Method::Karachi => "كراتشي (Karachi)",
            Method::Isna => "ISNA",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Prayer {
    Fajr,
    Sunrise,
    Dhuhr,
    Asr,
    Maghrib,
    Isha,
}

impl Prayer {
    pub const FIVE: [Prayer; 5] = [Prayer::Fajr, Prayer::Dhuhr, Prayer::Asr, Prayer::Maghrib, Prayer::Isha];
    pub const ALL: [Prayer; 6] = [Prayer::Fajr, Prayer::Sunrise, Prayer::Dhuhr, Prayer::Asr, Prayer::Maghrib, Prayer::Isha];

    pub fn name_ar(self) -> &'static str {
        match self {
            Prayer::Fajr => "الفجر",
            Prayer::Sunrise => "الشروق",
            Prayer::Dhuhr => "الظهر",
            Prayer::Asr => "العصر",
            Prayer::Maghrib => "المغرب",
            Prayer::Isha => "العشاء",
        }
    }

    pub fn name_en(self) -> &'static str {
        match self {
            Prayer::Fajr => "Fajr",
            Prayer::Sunrise => "Sunrise",
            Prayer::Dhuhr => "Dhuhr",
            Prayer::Asr => "Asr",
            Prayer::Maghrib => "Maghrib",
            Prayer::Isha => "Isha",
        }
    }
}

/// Minutes after local midnight for each prayer on a given day.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DayTimes {
    pub fajr: i64,
    pub sunrise: i64,
    pub dhuhr: i64,
    pub asr: i64,
    pub maghrib: i64,
    pub isha: i64,
}

impl DayTimes {
    pub fn get(self, p: Prayer) -> i64 {
        match p {
            Prayer::Fajr => self.fajr,
            Prayer::Sunrise => self.sunrise,
            Prayer::Dhuhr => self.dhuhr,
            Prayer::Asr => self.asr,
            Prayer::Maghrib => self.maghrib,
            Prayer::Isha => self.isha,
        }
    }

    pub fn all(self) -> [(Prayer, i64); 6] {
        [
            (Prayer::Fajr, self.fajr),
            (Prayer::Sunrise, self.sunrise),
            (Prayer::Dhuhr, self.dhuhr),
            (Prayer::Asr, self.asr),
            (Prayer::Maghrib, self.maghrib),
            (Prayer::Isha, self.isha),
        ]
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NextPrayer {
    pub prayer: Prayer,
    /// Minutes after midnight (may belong to tomorrow if Fajr is next).
    pub at_minutes: i64,
    /// Seconds remaining from `local_now`.
    pub remaining_secs: i64,
    /// Fraction elapsed (0.0..=1.0) since the previous prayer.
    pub progress: f32,
}

fn deg2rad(d: f64) -> f64 {
    d * PI / 180.0
}
fn rad2deg(r: f64) -> f64 {
    r * 180.0 / PI
}
fn fix_angle(a: f64) -> f64 {
    a - 360.0 * (a / 360.0).floor()
}
fn fix_hour(h: f64) -> f64 {
    h - 24.0 * (h / 24.0).floor()
}

/// Julian day number at 0h UTC for a Gregorian date.
fn julian_date(date: Date) -> f64 {
    (date.days() + 2_440_588) as f64 - 0.5
}

/// Returns `(declination_deg, equation_of_time_hours)`.
fn sun_position(jd: f64) -> (f64, f64) {
    let d = jd - 2_451_545.0;
    let g = fix_angle(357.529 + 0.985_600_28 * d);
    let q = fix_angle(280.459 + 0.985_647_36 * d);
    let l = fix_angle(q + 1.915 * deg2rad(g).sin() + 0.020 * deg2rad(2.0 * g).sin());
    let e = 23.439 - 0.000_000_36 * d;
    let ra = rad2deg((deg2rad(e).cos() * deg2rad(l).sin()).atan2(deg2rad(l).cos())) / 15.0;
    let ra = fix_hour(ra);
    let eqt = q / 15.0 - ra;
    let decl = rad2deg((deg2rad(e).sin() * deg2rad(l).sin()).asin());
    (decl, eqt)
}

fn mid_day(jd: f64, t: f64) -> f64 {
    let (_, eqt) = sun_position(jd + t);
    fix_hour(12.0 - eqt)
}

fn sun_angle_time(jd: f64, lat: f64, angle_deg: f64, t: f64, ccw: bool) -> f64 {
    let (decl, _) = sun_position(jd + t);
    let noon = mid_day(jd, t);
    let cos_h = (-deg2rad(angle_deg).sin() - deg2rad(decl).sin() * deg2rad(lat).sin()) / (deg2rad(decl).cos() * deg2rad(lat).cos());
    let clamped = cos_h.clamp(-1.0, 1.0);
    let h = rad2deg(clamped.acos()) / 15.0;
    noon + if ccw { -h } else { h }
}

fn asr_time(jd: f64, lat: f64, factor: f64, t: f64) -> f64 {
    let (decl, _) = sun_position(jd + t);
    let angle = -rad2deg((1.0 / (factor + (deg2rad(lat - decl)).abs().tan())).atan());
    sun_angle_time(jd, lat, angle, t, false)
}

/// Computes prayer times in minutes after local midnight.
/// `tz_offset_hours` is local UTC offset (e.g. `+2.0` for Cairo in winter, `+3.0` for Riyadh).
/// `offsets` are per-prayer manual minute adjustments `[fajr, sunrise, dhuhr, asr, maghrib, isha]`.
pub fn compute(date: Date, lat: f64, lon: f64, tz_offset_hours: f64, method: Method, hanafi_asr: bool, offsets: [i32; 6]) -> DayTimes {
    let jd = julian_date(date) - lon / (15.0 * 24.0);
    let (fajr_angle, isha_angle, isha_fixed_min) = method.params();

    let fajr_h = sun_angle_time(jd, lat, fajr_angle, 5.0 / 24.0, true);
    let sunrise_h = sun_angle_time(jd, lat, 0.833, 6.0 / 24.0, true);
    let dhuhr_h = mid_day(jd, 12.0 / 24.0);
    let asr_factor = if hanafi_asr { 2.0 } else { 1.0 };
    let asr_h = asr_time(jd, lat, asr_factor, 13.0 / 24.0);
    let sunset_h = sun_angle_time(jd, lat, 0.833, 18.0 / 24.0, false);
    let isha_h = match (isha_angle, isha_fixed_min) {
        (Some(a), _) => sun_angle_time(jd, lat, a, 18.0 / 24.0, false),
        (None, Some(m)) => sunset_h + m / 60.0,
        _ => sunset_h + 1.5,
    };

    let adjust = |h: f64, off: i32| -> i64 {
        let local_h = h + tz_offset_hours - lon / 15.0;
        let mins = (local_h * 60.0).round() as i64 + off as i64;
        mins.rem_euclid(1440)
    };

    DayTimes {
        fajr: adjust(fajr_h, offsets[0]),
        sunrise: adjust(sunrise_h, offsets[1]),
        dhuhr: adjust(dhuhr_h, offsets[2]),
        asr: adjust(asr_h, offsets[3]),
        maghrib: adjust(sunset_h, offsets[4]),
        isha: adjust(isha_h, offsets[5]),
    }
}

/// Finds the next obligatory prayer relative to `local_now`.
pub fn next(local_now: i64, lat: f64, lon: f64, tz_offset_hours: f64, method: Method, hanafi_asr: bool, offsets: [i32; 6]) -> NextPrayer {
    let today = Date::of(local_now);
    let times = compute(today, lat, lon, tz_offset_hours, method, hanafi_asr, offsets);
    let sec_of_day = local_now.rem_euclid(DAY);
    let mut prev_sec: Option<i64> = None;
    for p in Prayer::FIVE {
        let at = times.get(p);
        let at_sec = at * 60;
        if at_sec > sec_of_day {
            let start_sec = match prev_sec {
                Some(s) => s,
                None => compute(today.add(-1), lat, lon, tz_offset_hours, method, hanafi_asr, offsets).isha * 60 - DAY,
            };
            let span = (at_sec - start_sec).max(1) as f32;
            let elapsed = (sec_of_day - start_sec).max(0) as f32;
            return NextPrayer {
                prayer: p,
                at_minutes: at,
                remaining_secs: at_sec - sec_of_day,
                progress: (elapsed / span).clamp(0.0, 1.0),
            };
        }
        prev_sec = Some(at_sec);
    }
    // After Isha: next is tomorrow's Fajr.
    let tomorrow = compute(today.add(1), lat, lon, tz_offset_hours, method, hanafi_asr, offsets);
    let fajr = tomorrow.fajr;
    let start_sec = times.isha * 60;
    let end_sec = DAY + fajr * 60;
    let span = (end_sec - start_sec).max(1) as f32;
    let elapsed = (sec_of_day - start_sec).max(0) as f32;
    NextPrayer {
        prayer: Prayer::Fajr,
        at_minutes: fajr,
        remaining_secs: end_sec - sec_of_day,
        progress: (elapsed / span).clamp(0.0, 1.0),
    }
}

/// Helper to format a prayer countdown concisely (`1س 23د` or `45د` / `1h 23m`).
pub fn format_remaining(secs: i64, arabic: bool) -> String {
    let mins = (secs.max(0) + 59) / 60;
    let h = mins / 60;
    let m = mins % 60;
    if arabic {
        if h > 0 {
            format!("{h}س {m}د")
        } else {
            format!("{m}د")
        }
    } else if h > 0 {
        format!("{h}h {m}m")
    } else {
        format!("{m}m")
    }
}

/// Returns whether `local_now` is currently inside a prayer reminder tick slot.
pub fn should_show_ticker(local_now: i64, interval_minutes: u32, duration_seconds: u32) -> bool {
    let interval = (interval_minutes.max(1) as i64) * 60;
    let duration = (duration_seconds.clamp(3, 60) as i64).min(interval);
    let phase = local_now.rem_euclid(interval);
    phase < duration
}

/// Built-in presets for major Arab cities: `(name_ar, lat, lon, method, currency)`.
pub struct CityPreset {
    pub name_ar: &'static str,
    pub lat: f64,
    pub lon: f64,
    pub method: Method,
    pub currency: crate::config::BaseCurrency,
}

pub const CITY_PRESETS: &[CityPreset] = &[
    CityPreset { name_ar: "القاهرة", lat: 30.0444, lon: 31.2357, method: Method::Egypt, currency: crate::config::BaseCurrency::Egp },
    CityPreset { name_ar: "الإسكندرية", lat: 31.2001, lon: 29.9187, method: Method::Egypt, currency: crate::config::BaseCurrency::Egp },
    CityPreset { name_ar: "الرياض", lat: 24.7136, lon: 46.6753, method: Method::UmmAlQura, currency: crate::config::BaseCurrency::Sar },
    CityPreset { name_ar: "جدة", lat: 21.4858, lon: 39.1925, method: Method::UmmAlQura, currency: crate::config::BaseCurrency::Sar },
    CityPreset { name_ar: "دبي", lat: 25.2048, lon: 55.2708, method: Method::UmmAlQura, currency: crate::config::BaseCurrency::Aed },
    CityPreset { name_ar: "الكويت", lat: 29.3759, lon: 47.9774, method: Method::UmmAlQura, currency: crate::config::BaseCurrency::Kwd },
    CityPreset { name_ar: "الدوحة", lat: 25.2854, lon: 51.5310, method: Method::UmmAlQura, currency: crate::config::BaseCurrency::Qar },
    CityPreset { name_ar: "عمّان", lat: 31.9454, lon: 35.9284, method: Method::Mwl, currency: crate::config::BaseCurrency::Usd },
];

/// Helper to format remaining time for bar display.
pub fn current_minutes(local_now: i64) -> i64 {
    minutes(local_now)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cairo_times_are_ordered_and_sane() {
        // Cairo in winter (UTC+2)
        let d = Date::new(2026, 12, 26);
        let t = compute(d, 30.0444, 31.2357, 2.0, Method::Egypt, false, [0; 6]);
        assert!(t.fajr < t.sunrise && t.sunrise < t.dhuhr && t.dhuhr < t.asr && t.asr < t.maghrib && t.maghrib < t.isha, "{t:?}");
        // Rough winter Cairo sanity bounds:
        assert!((290..=340).contains(&t.fajr), "fajr={}", t.fajr);
        assert!((700..=735).contains(&t.dhuhr), "dhuhr={}", t.dhuhr);
        assert!((1000..=1045).contains(&t.maghrib), "maghrib={}", t.maghrib);
    }

    #[test]
    fn next_prayer_wraps_after_isha() {
        let d = Date::new(2026, 12, 26);
        let late = d.at(23 * 60);
        let n = next(late, 30.0444, 31.2357, 2.0, Method::Egypt, false, [0; 6]);
        assert_eq!(n.prayer, Prayer::Fajr);
        assert!(n.remaining_secs > 3600);
    }
}
