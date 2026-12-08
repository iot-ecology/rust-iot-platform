/*
Copyright 2024 - 2025 Zen HuiFer

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

    http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.
*/

use chrono::{DateTime, Local, Utc};
use chrono_tz::Tz;
use cron::Schedule;
use std::str::FromStr;

pub fn local_to_utc() -> i64 {
    // 获取当前本地时间
    let local_time = Local::now();

    // 获取北京时间（Asia/Shanghai 时区）
    let tz: Tz = "Asia/Shanghai".parse().unwrap();

    // 将本地时间转换为北京时间，再转换为 UTC 时间
    let beijing_time = local_time.with_timezone(&tz);
    let utc_time = beijing_time.with_timezone(&Utc);

    beijing_time.timestamp()
}

pub fn get_next_time(cron_expr: &str) -> Option<i64> {
    get_next_time_after(cron_expr, Utc::now())
}

fn get_next_time_after(cron_expr: &str, reference_time: DateTime<Utc>) -> Option<i64> {
    let schedule = Schedule::from_str(cron_expr).ok()?;
    let beijing_time = reference_time.with_timezone(&chrono::FixedOffset::east(8 * 3600));
    println!("当前时间: {}", beijing_time);
    schedule
        .after(&reference_time)
        .next()
        .map(|next_time| next_time.timestamp())
}

#[cfg(test)]
mod tests {
    use super::get_next_time_after;
    use chrono::{TimeZone, Utc};

    #[test]
    fn finds_next_daily_run_in_utc() {
        let reference = Utc.with_ymd_and_hms(2024, 11, 5, 11, 59, 0).unwrap();
        let expected = Utc.with_ymd_and_hms(2024, 11, 5, 12, 0, 0).unwrap();
        assert_eq!(
            get_next_time_after("0 0 12 * * *", reference),
            Some(expected.timestamp())
        );
    }

    #[test]
    fn skips_a_run_at_the_reference_time() {
        let reference = Utc.with_ymd_and_hms(2024, 11, 5, 12, 0, 0).unwrap();
        let expected = Utc.with_ymd_and_hms(2024, 11, 6, 12, 0, 0).unwrap();
        assert_eq!(
            get_next_time_after("0 0 12 * * *", reference),
            Some(expected.timestamp())
        );
    }

    #[test]
    fn returns_none_for_invalid_expression() {
        let reference = Utc.with_ymd_and_hms(2024, 11, 5, 11, 59, 0).unwrap();
        assert_eq!(
            get_next_time_after("invalid cron expression", reference),
            None
        );
    }

    #[test]
    fn returns_none_when_schedule_has_ended() {
        let cron_expr = "0 0 12 1 1 * 2024";
        let before_last_run = Utc.with_ymd_and_hms(2024, 1, 1, 11, 59, 0).unwrap();
        let last_run = Utc.with_ymd_and_hms(2024, 1, 1, 12, 0, 0).unwrap();
        assert_eq!(
            get_next_time_after(cron_expr, before_last_run),
            Some(last_run.timestamp())
        );
        assert_eq!(get_next_time_after(cron_expr, last_run), None);
    }
}
