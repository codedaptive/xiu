/// The count of days since 1970-01-01 of a proleptic Gregorian date on or after it (Howard Hinnant's
/// days_from_civil, the inverse of `civil_from_days` in utc_timestamp.rs). The year is counted from March, so each
/// 400-year era holds 146097 days and a leap day falls at the end of its year; 719468 is the days from 0000-03-01
/// to 1970-01-01.
pub fn days_from_civil(year: u64, month: u64, day: u64) -> u64 {
    let year = year - u64::from(month <= 2);
    let era = year / 400;
    let year_of_era = year % 400;
    let month_from_march = if month > 2 { month - 3 } else { month + 9 };
    let day_of_year = (153 * month_from_march + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}
