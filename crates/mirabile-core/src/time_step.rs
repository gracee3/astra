//! Exact fixed-offset duration steps and civil calendar steps.
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::{
    CalendarSpec, CivilDate, CivilDateTime, CivilTime, DomainValidate, TemporalAssertion,
    TimeZoneAssertion,
};

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TimeInterval {
    Second,
    Minute,
    TenMinutes,
    Hour,
    ThreeHours,
    TwelveHours,
    #[default]
    Day,
    TenDays,
    Month,
    Year,
    TenYears,
}

impl TimeInterval {
    pub const ALL: [Self; 11] = [
        Self::Second,
        Self::Minute,
        Self::TenMinutes,
        Self::Hour,
        Self::ThreeHours,
        Self::TwelveHours,
        Self::Day,
        Self::TenDays,
        Self::Month,
        Self::Year,
        Self::TenYears,
    ];
    pub const fn label(self) -> &'static str {
        match self {
            Self::Second => "1 second",
            Self::Minute => "1 minute",
            Self::TenMinutes => "10 minutes",
            Self::Hour => "60 minutes",
            Self::ThreeHours => "3 hours",
            Self::TwelveHours => "12 hours",
            Self::Day => "1 day",
            Self::TenDays => "10 days",
            Self::Month => "1 month",
            Self::Year => "1 year",
            Self::TenYears => "10 years",
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StepDirection {
    Backward,
    Forward,
}

#[derive(Clone, Copy, Debug, Error, Eq, PartialEq)]
pub enum TimeStepError {
    #[error("Time stepping requires a proleptic Gregorian date and UTC or a fixed offset")]
    Unsupported,
    #[error("The date is invalid or the step exceeds the supported civil year range")]
    OutOfRange,
}

/// Each calendar step clamps independently, without remembering an earlier day.
pub fn step_time(
    value: &TemporalAssertion,
    interval: TimeInterval,
    direction: StepDirection,
) -> Result<TemporalAssertion, TimeStepError> {
    if value.calendar != CalendarSpec::ProlepticGregorian
        || !matches!(
            value.zone,
            TimeZoneAssertion::UniversalTime | TimeZoneAssertion::FixedOffset(_)
        )
    {
        return Err(TimeStepError::Unsupported);
    }
    value
        .domain_validate()
        .map_err(|_| TimeStepError::OutOfRange)?;
    let sign: i64 = if direction == StepDirection::Forward {
        1
    } else {
        -1
    };
    let civil = value.civil_datetime;
    let date = civil.date;
    let months = match interval {
        TimeInterval::Month => Some(1),
        TimeInterval::Year => Some(12),
        TimeInterval::TenYears => Some(120),
        _ => None,
    };
    let next = if let Some(months) = months {
        let total = i64::from(date.year()) * 12 + i64::from(date.month()) - 1 + months * sign;
        let year = i32::try_from(total.div_euclid(12)).map_err(|_| TimeStepError::OutOfRange)?;
        let month =
            u8::try_from(total.rem_euclid(12) + 1).map_err(|_| TimeStepError::OutOfRange)?;
        CivilDateTime {
            date: CivilDate::new(year, month, date.day().min(days_in_month(year, month)))
                .map_err(|_| TimeStepError::OutOfRange)?,
            time: civil.time,
        }
    } else {
        let seconds = match interval {
            TimeInterval::Second => 1,
            TimeInterval::Minute => 60,
            TimeInterval::TenMinutes => 600,
            TimeInterval::Hour => 3600,
            TimeInterval::ThreeHours => 10800,
            TimeInterval::TwelveHours => 43200,
            TimeInterval::Day => 86400,
            TimeInterval::TenDays => 864_000,
            _ => unreachable!(),
        };
        let total = i64::from(civil.time.seconds_since_midnight()) + seconds * sign;
        let mut next_date = date;
        for _ in 0..total.div_euclid(86400).unsigned_abs() {
            next_date = adjacent_date(next_date, total.div_euclid(86400) > 0)?;
        }
        let daytime = total.rem_euclid(86400);
        CivilDateTime {
            date: next_date,
            time: CivilTime::new(
                u8::try_from(daytime / 3600).map_err(|_| TimeStepError::OutOfRange)?,
                u8::try_from(daytime % 3600 / 60).map_err(|_| TimeStepError::OutOfRange)?,
                u8::try_from(daytime % 60).map_err(|_| TimeStepError::OutOfRange)?,
            )
            .map_err(|_| TimeStepError::OutOfRange)?,
        }
    };
    Ok(TemporalAssertion {
        civil_datetime: next,
        ..value.clone()
    })
}

fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}
fn adjacent_date(date: CivilDate, forward: bool) -> Result<CivilDate, TimeStepError> {
    let (mut year, mut month, mut day) = (date.year(), date.month(), date.day());
    if forward {
        if day < days_in_month(year, month) {
            day += 1;
        } else {
            day = 1;
            if month < 12 {
                month += 1;
            } else {
                month = 1;
                year = year.checked_add(1).ok_or(TimeStepError::OutOfRange)?;
            }
        }
    } else if day > 1 {
        day -= 1;
    } else {
        if month > 1 {
            month -= 1;
        } else {
            month = 12;
            year = year.checked_sub(1).ok_or(TimeStepError::OutOfRange)?;
        }
        day = days_in_month(year, month);
    }
    CivilDate::new(year, month, day).map_err(|_| TimeStepError::OutOfRange)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Offset;
    fn at(year: i32, month: u8, day: u8) -> TemporalAssertion {
        TemporalAssertion {
            civil_datetime: CivilDateTime {
                date: CivilDate::new(year, month, day).unwrap(),
                time: CivilTime::new(23, 59, 59).unwrap(),
            },
            calendar: CalendarSpec::ProlepticGregorian,
            zone: TimeZoneAssertion::FixedOffset(Offset::from_seconds(-18000).unwrap()),
            disambiguation: None,
        }
    }
    #[test]
    fn every_duration_round_trips_and_preserves_offset() {
        let original = at(2000, 2, 28);
        for interval in TimeInterval::ALL.into_iter().take(8) {
            let next = step_time(&original, interval, StepDirection::Forward).unwrap();
            assert_eq!(next.zone, original.zone);
            assert_eq!(
                step_time(&next, interval, StepDirection::Backward).unwrap(),
                original
            );
        }
        assert_eq!(
            step_time(&original, TimeInterval::Second, StepDirection::Forward)
                .unwrap()
                .civil_datetime
                .date,
            CivilDate::new(2000, 2, 29).unwrap()
        );
    }
    #[test]
    fn calendar_clamping_is_independent_and_centuries_are_correct() {
        let february = step_time(
            &at(2025, 1, 31),
            TimeInterval::Month,
            StepDirection::Forward,
        )
        .unwrap();
        let march = step_time(&february, TimeInterval::Month, StepDirection::Forward).unwrap();
        assert_eq!(
            march.civil_datetime.date,
            CivilDate::new(2025, 3, 28).unwrap()
        );
        assert_eq!(march.civil_datetime.time, february.civil_datetime.time);
        assert_eq!(
            step_time(
                &at(2000, 2, 29),
                TimeInterval::Year,
                StepDirection::Backward
            )
            .unwrap()
            .civil_datetime
            .date,
            CivilDate::new(1999, 2, 28).unwrap()
        );
        assert!(step_time(&at(1900, 2, 29), TimeInterval::Day, StepDirection::Forward).is_err());
        assert!(
            step_time(
                &at(i32::MAX, 12, 31),
                TimeInterval::Second,
                StepDirection::Forward
            )
            .is_err()
        );
    }
}
