// The writer's own date and hour, and the day that writing belongs to.
// Whole days are counted, never seconds, so a change to or from summer time
// can neither skip a day nor give one twice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Now {
    // Counted from 1970-01-01, in local time.
    pub day: i64,
    pub hour: u8,
}
#[cfg(windows)]
pub fn now() -> Now {
    use windows_sys::Win32::{Foundation::SYSTEMTIME, System::SystemInformation::GetLocalTime};
    let mut time = SYSTEMTIME::default();
    // SAFETY: Windows only fills in the structure it is given.
    unsafe { GetLocalTime(&mut time) };
    Now {
        day: count(time.wYear.into(), time.wMonth.into(), time.wDay.into()),
        hour: time.wHour as u8,
    }
}
#[cfg(unix)]
pub fn now() -> Now {
    // SAFETY: both calls only fill in the structures they are given, and a
    // zeroed tm is a valid one.
    let time = unsafe {
        let mut time: libc::tm = std::mem::zeroed();
        let seconds = libc::time(std::ptr::null_mut());
        libc::localtime_r(&seconds, &mut time);
        time
    };
    let (year, month) = (i64::from(time.tm_year) + 1900, i64::from(time.tm_mon) + 1);
    Now {
        day: count(year, month, time.tm_mday.into()),
        hour: time.tm_hour as u8,
    }
}
// Before the hour that ends a day, it is still the day before.
pub fn writing_day(now: Now, ends: u8) -> i64 {
    now.day - i64::from(now.hour < ends)
}
// A day as NEO names it: 2026-12-24.
#[cfg_attr(not(test), expect(dead_code, reason = "Task 38 keeps the days"))]
pub fn name(day: i64) -> String {
    let (year, month, day) = date(day);
    format!("{year:04}-{month:02}-{day:02}")
}
#[cfg_attr(not(test), expect(dead_code, reason = "Task 38 keeps the days"))]
pub fn day(text: &str) -> Option<i64> {
    let mut parts = text.splitn(3, '-').map(|part| part.parse().ok());
    let (year, month, day) = (parts.next()??, parts.next()??, parts.next()??);
    if !(0..=9999).contains(&year) || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    // A date that does not exist comes back under another name.
    Some(count(year, month, day)).filter(|days| name(*days) == text)
}
// Days since 1970 of a calendar date. The year is taken to begin in March.
fn count(year: i64, month: i64, day: i64) -> i64 {
    let year = year - i64::from(month <= 2);
    let (era, of_era) = (year.div_euclid(400), year.rem_euclid(400));
    let of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    era * 146_097 + of_era * 365 + of_era / 4 - of_era / 100 + of_year - 719_468
}
// The calendar date, as year, month and day.
pub fn date(days: i64) -> (i64, i64, i64) {
    let days = days + 719_468;
    let (era, of_era) = (days.div_euclid(146_097), days.rem_euclid(146_097));
    let year = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year + year / 4 - year / 100);
    let shifted = (5 * of_year + 2) / 153;
    let day = of_year - (153 * shifted + 2) / 5 + 1;
    let month = if shifted < 10 {
        shifted + 3
    } else {
        shifted - 9
    };
    (year + era * 400 + i64::from(month <= 2), month, day)
}
#[cfg(test)]
#[path = "clock_tests.rs"]
mod tests;
