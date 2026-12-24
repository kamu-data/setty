#![cfg(feature = "fmt-yaml")]

/////////////////////////////////////////////////////////////////////////////////////////

#[cfg(feature = "types-chrono")]
#[test]
fn test_rfc3339() {
    #[derive(setty::Config)]
    struct Cfg {
        dt: setty::types::DateTime,
    }

    //
    let cfg: Cfg = setty::Config::new()
        .with_source(serde_json::json!({
            "dt": "1996-12-19T16:39:57-08:00",
        }))
        .extract()
        .unwrap();

    assert_eq!(
        *cfg.dt.as_chrono(),
        chrono::DateTime::<chrono::FixedOffset>::from_naive_utc_and_offset(
            chrono::NaiveDateTime::new(
                chrono::NaiveDate::from_ymd_opt(1996, 12, 20).unwrap(),
                chrono::NaiveTime::from_hms_opt(0, 39, 57).unwrap()
            ),
            chrono::FixedOffset::west_opt(8 * 3600).unwrap(),
        )
    );

    pretty_assertions::assert_eq!(
        serde_json::to_value(&cfg).unwrap(),
        serde_json::json!({"dt": "1996-12-19T16:39:57-08:00"}),
    );
}

/////////////////////////////////////////////////////////////////////////////////////////

#[cfg(feature = "types-jiff")]
#[test]
fn test_jiff_timestamp() {
    #[derive(setty::Config)]
    struct Cfg {
        ts: setty::types::Timestamp,
    }

    //
    let cfg: Cfg = setty::Config::new()
        .with_source(serde_json::json!({
            "ts": "1996-12-19T16:39:57-08:00",
        }))
        .extract()
        .unwrap();

    assert_eq!(
        *cfg.ts.as_jiff(),
        jiff::Timestamp::from_second(851_042_397).unwrap(),
    );

    // Offset is normalized to UTC
    pretty_assertions::assert_eq!(
        serde_json::to_value(&cfg).unwrap(),
        serde_json::json!({"ts": "1996-12-20T00:39:57Z"}),
    );

    // Sub-second precision is preserved
    let cfg: Cfg = setty::Config::new()
        .with_source(serde_json::json!({
            "ts": "1996-12-20T00:39:57.123Z",
        }))
        .extract()
        .unwrap();

    pretty_assertions::assert_eq!(
        serde_json::to_value(&cfg).unwrap(),
        serde_json::json!({"ts": "1996-12-20T00:39:57.123Z"}),
    );

    // Invalid values are rejected
    let res = setty::Config::<Cfg>::new()
        .with_source(serde_json::json!({
            "ts": "1996-12-20",
        }))
        .extract();
    assert!(res.is_err());
}

/////////////////////////////////////////////////////////////////////////////////////////
