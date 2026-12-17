use rng_core::models::{date_time_error::DateTimeError, game_date::GameDate};

const GOOD_DATES: [&[u8]; 13] = [
    &[], // 0月 存在しないため空白
    &[
        1, 2, 6, 7, 8, 9, 10, 14, 15, 16, 17, 18, 19, 22, 23, 24, 25, 26, 30, 31,
    ], // 1月
    &[], // 2月
    &[
        1, 2, 3, 6, 7, 8, 9, 10, 11, 14, 15, 16, 17, 18, 19, 22, 23, 24, 25, 26, 27, 30, 31,
    ], // 3月
    &[6, 7, 8, 12, 15, 16, 17, 23, 24, 26, 27, 29], // 4月
    &[
        1, 2, 6, 7, 8, 9, 10, 14, 15, 16, 17, 18, 19, 22, 23, 24, 25, 26, 30, 31,
    ], // 5月
    &[], // 6月
    &[
        1, 2, 3, 6, 7, 8, 9, 10, 11, 14, 15, 16, 17, 18, 19, 22, 23, 24, 25, 26, 27, 30, 31,
    ], // 7月
    &[4, 6, 7, 12, 13, 15, 16, 17, 20, 23, 24, 26, 27, 29], // 8月
    &[
        1, 2, 6, 7, 8, 9, 10, 14, 15, 16, 17, 18, 19, 22, 23, 24, 25, 26, 30,
    ], // 9月
    &[], // 10月
    &[
        1, 2, 3, 6, 7, 8, 9, 10, 11, 14, 15, 16, 17, 18, 19, 22, 23, 24, 25, 26, 27, 30,
    ], // 11月
    &[4, 6, 7, 10, 12, 13, 15, 16, 17, 19, 20, 23, 24, 26, 27, 29], // 12月
];

pub(crate) fn build_good_dates() -> Result<Vec<GameDate>, DateTimeError> {
    let mut dates = Vec::new();
    for month in 1..=12 {
        for &day in GOOD_DATES[usize::from(month)] {
            for year in 0..=99 {
                dates.push(GameDate::try_new(year, month, day)?);
            }
        }
    }
    Ok(dates)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn good_dates_include_only_listed_days_across_the_ds_calendar() {
        let dates = build_good_dates().unwrap();
        let mut actual = dates.into_iter();
        for year in 0..=99 {
            for month in 1..=12 {
                for day in 1..=GameDate::try_new(year, month, 1).unwrap().days_in_month() {
                    if GOOD_DATES[usize::from(month)].contains(&day) {
                        assert_eq!(
                            actual.next(),
                            Some(GameDate::try_new(year, month, day).unwrap())
                        );
                    }
                }
            }
        }
        assert_eq!(actual.next(), None);
    }
}
