
pub(crate) fn plan_expired(deadline: &str, now: &str) -> bool {
    match (unix_seconds(deadline), unix_seconds(now)) {
        (Some(deadline), Some(now)) => now >= deadline,
        _ => false,
    }
}

fn unix_seconds(value: &str) -> Option<i64> {
    let (body, offset) = if let Some(body) = value.strip_suffix('Z') {
        (body, 0)
    } else if value.len() >= 6 {
        let (body, zone) = value.split_at(value.len() - 6);
        let sign = match zone.as_bytes().first()? {
            b'+' => 1,
            b'-' => -1,
            _ => return None,
        };
        if zone.as_bytes().get(3) != Some(&b':') {
            return None;
        }
        let hours: i64 = zone[1..3].parse().ok()?;
        let minutes: i64 = zone[4..6].parse().ok()?;
        if hours > 23 || minutes > 59 {
            return None;
        }
        (body, sign * (hours * 3600 + minutes * 60))
    } else {
        return None;
    };
    if body.len() != 19 {
        return None;
    }
    let bytes = body.as_bytes();
    if bytes[4] != b'-' || bytes[7] != b'-' || bytes[10] != b'T' || bytes[13] != b':' || bytes[16] != b':' {
        return None;
    }
    let year: i32 = body[0..4].parse().ok()?;
    let month: u32 = body[5..7].parse().ok()?;
    let day: u32 = body[8..10].parse().ok()?;
    let hour: i64 = body[11..13].parse().ok()?;
    let minute: i64 = body[14..16].parse().ok()?;
    let second: i64 = body[17..19].parse().ok()?;
    if hour > 23 || minute > 59 || second > 59 {
        return None;
    }
    Some(i64::from(civil_days(year, month, day)?) * 86400 + hour * 3600 + minute * 60 + second - offset)
}

/// The same instant written in a fixed offset, as `YYYY-MM-DDTHH:MM:SS`. The offset is minutes east of UTC.
pub(crate) fn local_stamp(value: &str, offset_minutes: i32) -> Option<String> {
    if !(-14 * 60..=14 * 60).contains(&offset_minutes) {
        return None;
    }
    let seconds = unix_seconds(&strip_fraction(value))?;
    let shifted = seconds.checked_add(i64::from(offset_minutes).checked_mul(60)?)?;
    let (year, month, day) = civil_from_unix_days(shifted.div_euclid(86400))?;
    let time = u32::try_from(shifted.rem_euclid(86400)).ok()?;
    Some(format!("{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}", time / 3600, (time % 3600) / 60, time % 60))
}

fn strip_fraction(value: &str) -> std::borrow::Cow<'_, str> {
    let Some(dot) = value.rfind('.') else {
        return std::borrow::Cow::Borrowed(value);
    };
    let Some(zone_at) = value[dot + 1..].find(['Z', '+', '-']) else {
        return std::borrow::Cow::Borrowed(value);
    };
    let fraction = &value[dot + 1..dot + 1 + zone_at];
    if fraction.is_empty() || !fraction.bytes().all(|byte| byte.is_ascii_digit()) {
        return std::borrow::Cow::Borrowed(value);
    }
    std::borrow::Cow::Owned(format!("{}{}", &value[..dot], &value[dot + 1 + zone_at..]))
}

pub(super) fn calendar_date(value: &str) -> Option<(i32, u32, u32)> {
    let bytes = value.as_bytes();
    if bytes.len() < 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return None;
    }
    let year: i32 = value.get(0..4)?.parse().ok()?;
    let month: u32 = value.get(5..7)?.parse().ok()?;
    let day: u32 = value.get(8..10)?.parse().ok()?;
    let _ = civil_days(year, month, day)?;
    Some((year, month, day))
}

fn leap(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

pub(super) fn civil_days(year: i32, month: u32, day: u32) -> Option<i32> {
    let length = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if leap(year) {
                29
            } else {
                28
            }
        }
        _ => return None,
    };
    if day < 1 || day > length {
        return None;
    }
    let year = i64::from(year);
    let month = i64::from(month);
    let day = i64::from(day);
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let yoe = (year - era * 400) as u64;
    let month_index = if month > 2 { month - 3 } else { month + 9 };
    let day_of_year = (153 * month_index + 2) / 5 + day - 1;
    let day_of_era = yoe * 365 + yoe / 4 - yoe / 100 + day_of_year as u64;
    i32::try_from(era * 146097 + i64::try_from(day_of_era).ok()? - 719468).ok()
}

fn civil_from_unix_days(day: i64) -> Option<(i32, u32, u32)> {
    let z = day + 719468;
    let era = z.div_euclid(146097);
    let doe = u64::try_from(z - era * 146097).ok()?;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let year = i64::try_from(yoe).ok()? + era * 400;
    let day_of_year = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let date = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 { month_index + 3 } else { month_index - 9 };
    let year = if month <= 2 { year + 1 } else { year };
    Some((i32::try_from(year).ok()?, u32::try_from(month).ok()?, u32::try_from(date).ok()?))
}
