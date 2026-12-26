//! Against a made-up reply in Open-Meteo's shape: no internet is needed

use super::*;
use std::cell::Cell;

/// Midnight UTC on Sunday 2026-12-27
const SUNDAY: i64 = 1_798_329_600;
/// The city is five and a half hours ahead of UTC
const OFFSET: i64 = 19_800;

struct Dir(PathBuf);
impl Dir {
    fn new(name: &str) -> Dir {
        let dir = std::env::temp_dir().join(format!("umfa-weather-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("cities.tsv"), "7\tTestville\t\tSomewhere\tNowhere\t12.3456\t-7.8901\n8\tOtherton\t\tSomewhere\tNowhere\t1\t2\nrubbish\n9\tBad\t\t\t\t99\t2\n").unwrap();
        Dir(dir)
    }
    fn places(&self) -> Places {
        Places { cities: self.0.join("cities.tsv"), choice: self.0.join("choice/weather.json"), cache: self.0.join("cache/weather.json") }
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Seven days from the city's Sunday, hour by hour. It was asked at 09:15 there,
/// and hour n of the list is n degrees.
fn reply() -> Value {
    let midnight = SUNDAY - OFFSET; // the city's midnight, in UTC
    let hours: Vec<i64> = (0..168).map(|h| midnight + h * 3600).collect();
    let days: Vec<i64> = (0..7).map(|d| midnight + d * 86_400).collect();
    json!({
        "utc_offset_seconds": OFFSET,
        "current": { "time": asked(), "temperature_2m": 24.4, "weather_code": 0, "is_day": 1 },
        "hourly": {
            "time": hours,
            "temperature_2m": (0..168).collect::<Vec<i64>>(),
            "weather_code": vec![3; 168],
            "is_day": (0..168).map(|h| ((6..18).contains(&(h % 24))) as i64).collect::<Vec<_>>(),
        },
        "daily": {
            "time": days,
            "weather_code": [0, 1, 2, 3, 61, 71, 95],
            "temperature_2m_max": [30, 25, 26, 23, 22, 21, 20],
            "temperature_2m_min": [20, 15, 16, 13, 12, 11, 10],
        },
    })
}

fn asked() -> i64 {
    SUNDAY - OFFSET + 9 * 3600 + 15 * 60
}

#[test]
fn the_report_is_told_in_the_citys_own_time() {
    let shown = report(&reply(), asked()).unwrap();
    assert_eq!(shown["now"], json!({ "temp": 24.4, "code": 0, "day": true }));
    // The six hours after the running one
    assert_eq!(shown["hours"].as_array().unwrap().len(), 6);
    assert_eq!(shown["hours"][0], json!({ "hour": 10, "temp": 10.0, "code": 3, "day": true }));
    // The four days after today, which is a Sunday
    let weekdays: Vec<i64> = shown["days"].as_array().unwrap().iter().map(|d| d["weekday"].as_i64().unwrap()).collect();
    assert_eq!(weekdays, [1, 2, 3, 4]);
    assert_eq!(shown["days"][0], json!({ "weekday": 1, "code": 1, "high": 25.0, "low": 15.0 }));
}

#[test]
fn an_older_reply_moves_on_with_the_clock() {
    // Three hours on, at 12:15: "now" is the 12 o'clock hour
    let shown = report(&reply(), asked() + 3 * 3600).unwrap();
    assert_eq!(shown["now"]["temp"], json!(12.0));
    assert_eq!(shown["hours"][0]["hour"], json!(13));
    // Past the city's midnight, Monday is today
    let shown = report(&reply(), asked() + 15 * 3600).unwrap();
    assert_eq!(shown["days"][0]["weekday"], json!(2));
}

#[test]
fn a_reply_that_is_not_a_forecast_is_refused() {
    assert!(report(&json!({}), asked()).is_none());
    assert!(report(&json!({ "error": true, "reason": "no" }), asked()).is_none());
}

#[test]
fn only_a_city_of_the_list_is_chosen() {
    let dir = Dir::new("choose");
    let places = dir.places();
    assert!(chosen(&places).is_none());
    assert!(choose(&places, 1000).is_err());
    assert!(choose(&places, 9).is_err()); // no such latitude
    choose(&places, 7).unwrap();
    assert_eq!(chosen(&places).unwrap(), City { id: 7, name: "Testville".into(), latitude: 12.3456, longitude: -7.8901 });
    assert!(address(&chosen(&places).unwrap()).contains("latitude=12.35&longitude=-7.89&"));
}

#[test]
fn nothing_is_asked_without_a_city() {
    let dir = Dir::new("nocity");
    let shown = show(&dir.places(), asked(), |_| panic!("asked the internet"));
    assert_eq!(shown, json!({ "state": "nocity" }));
}

#[test]
fn the_forecast_is_asked_for_once_an_hour_and_dropped_after_a_day() {
    let dir = Dir::new("cache");
    let places = dir.places();
    choose(&places, 7).unwrap();
    let asks = Cell::new(0);
    let good = |_: &str| {
        asks.set(asks.get() + 1);
        Some(reply().to_string())
    };
    let down = |_: &str| None;

    assert_eq!(show(&places, asked(), down), json!({ "state": "offline", "city": "Testville" }));
    let shown = show(&places, asked(), good);
    assert_eq!((shown["state"].as_str(), shown["city"].as_str(), shown["fetched"].as_i64()), (Some("ok"), Some("Testville"), Some(asked())));
    show(&places, asked() + FRESH - 1, good);
    assert_eq!(asks.get(), 1);
    show(&places, asked() + FRESH, good);
    assert_eq!(asks.get(), 2);
    // No answer: the last one is shown as old, then not at all
    assert_eq!(show(&places, asked() + 3 * FRESH, down)["state"], json!("old"));
    assert_eq!(show(&places, asked() + FRESH + USABLE, down)["state"], json!("offline"));
    // An answer that is not a forecast does not replace the last one
    assert_eq!(show(&places, asked() + 3 * FRESH, |_| Some("<html>".into()))["state"], json!("old"));
    // Another city: the kept forecast is not its own
    choose(&places, 8).unwrap();
    assert_eq!(show(&places, asked() + FRESH, down), json!({ "state": "offline", "city": "Otherton" }));
}
