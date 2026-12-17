//! Holiday models shared by holiday configuration, CSV transfer and calendar.

use std::collections::HashSet;

use chrono::NaiveDate;
use serde::de::Error as DeError;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::constants::holidays::{HOLIDAY_CONFIG_VERSION, LEGACY_HOLIDAY_NAME};

/// One holiday entry: an ISO date (`YYYY-MM-DD` JSON) and its display name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct Holiday {
    pub date: NaiveDate,
    pub name: String,
}

/// Persisted holiday configuration, canonical schema v2.
///
/// Serialization always emits `{ "version": 2, "holidays": [{ date, name }] }`.
/// Deserialization accepts both the canonical v2 shape and the legacy v1
/// dates-only shape (`{ "holidays": ["YYYY-MM-DD", ...] }`), mapping legacy
/// dates to `Holiday { date, name: LEGACY_HOLIDAY_NAME }`, sorting by date and
/// de-duplicating legacy dates (keeping the first entry).
#[derive(Debug, Clone, PartialEq, Eq, specta::Type)]
pub struct HolidayConfig {
    pub version: u32,
    pub holidays: Vec<Holiday>,
}

impl HolidayConfig {
    /// Empty canonical v2 configuration.
    pub fn empty() -> Self {
        Self {
            version: HOLIDAY_CONFIG_VERSION,
            holidays: Vec::new(),
        }
    }
}

impl Serialize for HolidayConfig {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        #[derive(Serialize)]
        struct CanonicalHolidayConfig<'a> {
            version: u32,
            holidays: &'a [Holiday],
        }

        CanonicalHolidayConfig {
            version: HOLIDAY_CONFIG_VERSION,
            holidays: &self.holidays,
        }
        .serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for HolidayConfig {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = serde_json::Value::deserialize(deserializer)?;
        Self::from_json_value(value).map_err(D::Error::custom)
    }
}

impl HolidayConfig {
    fn from_json_value(value: serde_json::Value) -> Result<Self, String> {
        let object = value
            .as_object()
            .ok_or_else(|| "Cấu hình ngày lễ phải là một đối tượng JSON.".to_string())?;

        let version = match object.get("version") {
            None | Some(serde_json::Value::Null) => None,
            Some(raw) => {
                let parsed = raw
                    .as_u64()
                    .ok_or_else(|| "Trường version của cấu hình ngày lễ phải là số nguyên.".to_string())?;
                if parsed != 1 && parsed != 2 {
                    return Err(format!(
                        "Phiên bản cấu hình ngày lễ không được hỗ trợ: {parsed}."
                    ));
                }
                Some(parsed)
            }
        };

        let raw_holidays = object
            .get("holidays")
            .and_then(serde_json::Value::as_array)
            .ok_or_else(|| "Cấu hình ngày lễ thiếu danh sách holidays.".to_string())?;

        let has_strings = raw_holidays.iter().any(serde_json::Value::is_string);
        let has_objects = raw_holidays.iter().any(serde_json::Value::is_object);
        let has_other = raw_holidays
            .iter()
            .any(|entry| !entry.is_string() && !entry.is_object());
        if has_other {
            return Err("Phần tử holidays phải là chuỗi ngày hoặc đối tượng {date, name}.".to_string());
        }
        if has_strings && has_objects {
            return Err("Danh sách holidays không được trộn lẫn chuỗi ngày và đối tượng.".to_string());
        }

        let is_legacy = match version {
            Some(1) => {
                if has_objects {
                    return Err("Cấu hình ngày lễ version 1 chỉ hỗ trợ mảng ngày ISO.".to_string());
                }
                true
            }
            Some(2) => {
                if has_strings {
                    return Err("Cấu hình ngày lễ version 2 chỉ hỗ trợ mảng đối tượng {date, name}.".to_string());
                }
                false
            }
            _ => has_strings,
        };

        if is_legacy {
            let mut holidays = Vec::with_capacity(raw_holidays.len());
            for entry in raw_holidays {
                let text = entry
                    .as_str()
                    .ok_or_else(|| "Ngày lễ legacy phải là chuỗi ISO YYYY-MM-DD.".to_string())?;
                let date = parse_iso_date_strict(text)
                    .ok_or_else(|| format!("Ngày lễ legacy không hợp lệ: {text}."))?;
                holidays.push(Holiday {
                    date,
                    name: LEGACY_HOLIDAY_NAME.to_string(),
                });
            }
            holidays.sort_by_key(|holiday| holiday.date);
            let mut seen = HashSet::new();
            holidays.retain(|holiday| seen.insert(holiday.date));
            return Ok(Self {
                version: HOLIDAY_CONFIG_VERSION,
                holidays,
            });
        }

        let mut holidays = Vec::with_capacity(raw_holidays.len());
        let mut seen = HashSet::new();
        for entry in raw_holidays {
            let mut holiday: Holiday = serde_json::from_value(entry.clone())
                .map_err(|err| format!("Ngày lễ không hợp lệ trong cấu hình: {err}"))?;
            holiday.name = holiday.name.trim().to_string();
            if holiday.name.is_empty() {
                return Err("Tên ngày lễ trong cấu hình không được để trống.".to_string());
            }
            if !seen.insert(holiday.date) {
                return Err(format!(
                    "Ngày lễ {} bị trùng trong cấu hình.",
                    holiday.date
                ));
            }
            holidays.push(holiday);
        }
        holidays.sort_by_key(|holiday| holiday.date);

        Ok(Self {
            version: HOLIDAY_CONFIG_VERSION,
            holidays,
        })
    }
}

/// Parse an ISO `YYYY-MM-DD` date strictly (4-digit year, 2-digit month/day,
/// real calendar date). Returns `None` for any other shape or invalid date.
pub fn parse_iso_date_strict(value: &str) -> Option<NaiveDate> {
    let bytes = value.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return None;
    }
    if !bytes[..4].iter().all(u8::is_ascii_digit)
        || !bytes[5..7].iter().all(u8::is_ascii_digit)
        || !bytes[8..10].iter().all(u8::is_ascii_digit)
    {
        return None;
    }
    let year: i32 = value[0..4].parse().ok()?;
    let month: u32 = value[5..7].parse().ok()?;
    let day: u32 = value[8..10].parse().ok()?;
    NaiveDate::from_ymd_opt(year, month, day)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    #[test]
    fn holiday_round_trips_with_iso_date_and_camel_case_keys() {
        let holiday = Holiday {
            date: date(2026, 11, 3),
            name: "文化の日".to_string(),
        };
        let value = serde_json::to_value(&holiday).unwrap();
        assert_eq!(
            value,
            json!({ "date": "2026-11-03", "name": "文化の日" })
        );

        let parsed: Holiday = serde_json::from_value(value).unwrap();
        assert_eq!(parsed, holiday);
        assert_eq!(
            serde_json::to_string(&holiday).unwrap(),
            r#"{"date":"2026-11-03","name":"文化の日"}"#
        );
    }

    #[test]
    fn holiday_rejects_invalid_dates() {
        for invalid_date in ["2026/11/03", "2026-02-30", "not-a-date", ""] {
            let result = serde_json::from_value::<Holiday>(json!({
                "date": invalid_date,
                "name": "Ngày lễ",
            }));
            assert!(
                result.is_err(),
                "date '{invalid_date}' must be rejected as invalid"
            );
        }
    }

    #[test]
    fn holiday_requires_name_field() {
        let result = serde_json::from_value::<Holiday>(json!({ "date": "2026-11-03" }));
        assert!(result.is_err());
    }

    #[test]
    fn holiday_config_accepts_legacy_v1_sorts_dedups_and_maps_default_name() {
        let parsed: HolidayConfig = serde_json::from_value(json!({
            "holidays": ["2026-11-23", "2026-11-03", "2026-11-23"]
        }))
        .unwrap();
        assert_eq!(parsed.version, HOLIDAY_CONFIG_VERSION);
        assert_eq!(
            parsed.holidays,
            vec![
                Holiday {
                    date: date(2026, 11, 3),
                    name: LEGACY_HOLIDAY_NAME.to_string(),
                },
                Holiday {
                    date: date(2026, 11, 23),
                    name: LEGACY_HOLIDAY_NAME.to_string(),
                },
            ]
        );
    }

    #[test]
    fn holiday_config_serializes_canonical_v2_and_round_trips() {
        let config = HolidayConfig {
            version: 1,
            holidays: vec![
                Holiday {
                    date: date(2026, 11, 23),
                    name: " 勤労感謝の日 ".to_string(),
                },
                Holiday {
                    date: date(2026, 11, 3),
                    name: " 文化の日 ".to_string(),
                },
            ],
        };
        let value = serde_json::to_value(&config).unwrap();
        assert_eq!(value["version"], json!(2));
        assert_eq!(value["holidays"][0]["date"], json!("2026-11-23"));

        let parsed: HolidayConfig = serde_json::from_value(json!({
            "version": 2,
            "holidays": [
                { "date": "2026-11-23", "name": "勤労感謝の日" },
                { "date": "2026-11-03", "name": " 文化の日 " }
            ]
        }))
        .unwrap();
        assert_eq!(parsed.version, HOLIDAY_CONFIG_VERSION);
        assert_eq!(parsed.holidays[0].date, date(2026, 11, 3));
        assert_eq!(parsed.holidays[0].name, "文化の日");
    }

    #[test]
    fn holiday_config_rejects_unsupported_versions_and_invalid_entries() {
        for value in [
            json!({ "version": 3, "holidays": [] }),
            json!({ "version": 2, "holidays": ["2026-11-03"] }),
            json!({ "version": 1, "holidays": [{ "date": "2026-11-03", "name": "A" }] }),
            json!({ "holidays": ["2026-02-30"] }),
            json!({ "version": 2, "holidays": [{ "date": "2026-02-30", "name": "A" }] }),
            json!({ "version": 2, "holidays": [{ "date": "2026-11-03", "name": "   " }] }),
            json!({
                "version": 2,
                "holidays": [
                    { "date": "2026-11-03", "name": "A" },
                    { "date": "2026-11-03", "name": "B" }
                ]
            }),
        ] {
            assert!(
                serde_json::from_value::<HolidayConfig>(value.clone()).is_err(),
                "expected invalid config: {value}"
            );
        }
    }

    #[test]
    fn strict_iso_date_parser_accepts_only_real_padded_dates() {
        assert_eq!(parse_iso_date_strict("2026-11-03"), Some(date(2026, 11, 3)));
        assert_eq!(parse_iso_date_strict("2026-02-30"), None);
        assert_eq!(parse_iso_date_strict("2026-2-03"), None);
        assert_eq!(parse_iso_date_strict("2026/11/03"), None);
    }
}
