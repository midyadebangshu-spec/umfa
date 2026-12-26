//! The forecast behind the weather widget: which city was chosen, what
//! Open-Meteo last said about it, and what of that is still worth showing.
//!
//! Nothing is asked of the internet until a city is chosen, and then only its
//! position (to about a kilometre) is sent, at most once an hour.

use serde_json::{json, Value};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// A forecast is asked for again when it is this old
pub const FRESH: i64 = 60 * 60;
/// and is no longer shown when it is this old
pub const USABLE: i64 = 24 * 60 * 60;

/// Where things are kept
pub struct Places {
    /// The list of cities that comes with Umfa
    pub cities: PathBuf,
    /// The city the user chose
    pub choice: PathBuf,
    /// The last forecast
    pub cache: PathBuf,
}

impl Places {
    pub fn of_user() -> Places {
        let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_else(|| "/".into()));
        let folder = |name: &str, usual: &str| std::env::var_os(name).map(PathBuf::from).filter(|p| p.is_absolute()).unwrap_or_else(|| home.join(usual));
        Places {
            cities: std::env::var_os("UMFA_WEATHER_CITIES").map(PathBuf::from).unwrap_or_else(|| "/usr/share/umfa/cities.tsv".into()),
            choice: folder("XDG_CONFIG_HOME", ".config").join("umfa/weather.json"),
            cache: folder("XDG_CACHE_HOME", ".cache").join("umfa/weather.json"),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct City {
    pub id: u64,
    pub name: String,
    pub latitude: f64,
    pub longitude: f64,
}

/// One line of the list: number, name, name without accents, region, country,
/// latitude, longitude; separated by tabs
fn city_line(line: &str) -> Option<City> {
    let mut parts = line.split('\t');
    let id = parts.next()?.parse().ok()?;
    let name = parts.next()?.to_string();
    let latitude: f64 = parts.nth(3)?.parse().ok()?;
    let longitude: f64 = parts.next()?.parse().ok()?;
    let real = !name.is_empty() && (-90.0..=90.0).contains(&latitude) && (-180.0..=180.0).contains(&longitude);
    real.then_some(City { id, name, latitude, longitude })
}

/// Writes by way of a file of its own, so that nobody reads half of it
fn keep(path: &Path, what: &Value) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let part = path.with_extension(format!("part{}", std::process::id()));
    fs::write(&part, what.to_string())?;
    fs::rename(&part, path)
}

fn kept(path: &Path) -> Option<Value> {
    serde_json::from_str(&fs::read_to_string(path).ok()?).ok()
}

/// Remembers city number `id` of the list
pub fn choose(places: &Places, id: u64) -> Result<(), String> {
    let list = fs::read_to_string(&places.cities).map_err(|e| format!("The list of cities could not be read: {e}"))?;
    let city = list.lines().filter_map(city_line).find(|c| c.id == id).ok_or("There is no such city")?;
    let choice = json!({ "id": city.id, "name": city.name, "latitude": city.latitude, "longitude": city.longitude });
    keep(&places.choice, &choice).map_err(|e| format!("The city could not be saved: {e}"))
}

pub fn chosen(places: &Places) -> Option<City> {
    let choice = kept(&places.choice)?;
    Some(City {
        id: choice["id"].as_u64()?,
        name: choice["name"].as_str()?.to_string(),
        latitude: choice["latitude"].as_f64()?,
        longitude: choice["longitude"].as_f64()?,
    })
}

/// What is asked. The position is rounded to two places: about a kilometre.
pub fn address(city: &City) -> String {
    format!(
        "https://api.open-meteo.com/v1/forecast?latitude={:.2}&longitude={:.2}\
         &current=temperature_2m,weather_code,is_day\
         &hourly=temperature_2m,weather_code,is_day\
         &daily=weather_code,temperature_2m_max,temperature_2m_min\
         &timezone=auto&timeformat=unixtime&forecast_days=7",
        city.latitude, city.longitude
    )
}

/// The parts of a reply that are shown, as of `now`. Times in the reply are
/// seconds since 1970; `utc_offset_seconds` turns them into the city's own.
pub fn report(reply: &Value, now: i64) -> Option<Value> {
    let offset = reply["utc_offset_seconds"].as_i64()?;
    let at = |list: &Value, i: usize| list.get(i).and_then(Value::as_f64);
    let local_hour = |time: i64| (time + offset).rem_euclid(86_400) / 3600;
    let local_day = |time: i64| (time + offset).div_euclid(86_400);

    let hourly = &reply["hourly"];
    let mut hours: Vec<Value> = Vec::new();
    let mut latest = None; // the hour that is running now
    for (i, time) in hourly["time"].as_array()?.iter().enumerate() {
        let time = time.as_i64()?;
        let (Some(temp), Some(code), Some(day)) = (at(&hourly["temperature_2m"], i), at(&hourly["weather_code"], i), at(&hourly["is_day"], i)) else {
            continue;
        };
        let hour = json!({ "hour": local_hour(time), "temp": temp, "code": code as i64, "day": day != 0.0 });
        if time <= now {
            latest = Some((time, hour));
        } else if hours.len() < 6 {
            hours.push(hour);
        }
    }

    // What the reply called "now" is only so for a while; after that, the running hour
    let current = &reply["current"];
    let then = current["time"].as_i64()?;
    let present = match latest {
        Some((time, hour)) if time > then => hour,
        _ => json!({
            "temp": current["temperature_2m"].as_f64()?,
            "code": current["weather_code"].as_f64()? as i64,
            "day": current["is_day"].as_f64()? != 0.0,
        }),
    };

    // The days after today
    let daily = &reply["daily"];
    let days: Vec<Value> = daily["time"]
        .as_array()?
        .iter()
        .enumerate()
        .filter_map(|(i, time)| {
            let day = local_day(time.as_i64()?);
            (day > local_day(now)).then(|| {
                Some(json!({
                    // 0 is Sunday; the first day of 1970 was a Thursday
                    "weekday": (day + 4).rem_euclid(7),
                    "code": at(&daily["weather_code"], i)? as i64,
                    "high": at(&daily["temperature_2m_max"], i)?,
                    "low": at(&daily["temperature_2m_min"], i)?,
                }))
            })?
        })
        .take(4)
        .collect();

    Some(json!({ "now": present, "hours": hours, "days": days }))
}

/// What the widget shows. `fetch` asks the internet and gives the reply's text.
///
/// `state` is "nocity"; "ok"; "old" when a newer forecast could not be had; or
/// "offline" when there is none worth showing.
pub fn show(places: &Places, now: i64, fetch: impl Fn(&str) -> Option<String>) -> Value {
    let Some(city) = chosen(places) else { return json!({ "state": "nocity" }) };
    // A forecast of another city, or from a time the clock has not reached, is no use
    let mut last = kept(&places.cache).filter(|c| c["city"].as_u64() == Some(city.id) && c["fetched"].as_i64().is_some_and(|t| t <= now));
    let age = |c: &Value| now - c["fetched"].as_i64().unwrap_or(0);

    if last.as_ref().is_none_or(|c| age(c) >= FRESH) {
        let new = fetch(&address(&city))
            .and_then(|text| serde_json::from_str::<Value>(&text).ok())
            .filter(|reply| report(reply, now).is_some());
        if let Some(reply) = new {
            let new = json!({ "city": city.id, "fetched": now, "reply": reply });
            // If it cannot be kept it is still shown
            let _ = keep(&places.cache, &new);
            last = Some(new);
        }
    }

    let usable = last.filter(|c| age(c) < USABLE).and_then(|c| Some((report(&c["reply"], now)?, c["fetched"].as_i64()?, age(&c))));
    let Some((mut shown, fetched, age)) = usable else { return json!({ "state": "offline", "city": city.name }) };
    shown["state"] = json!(if age < FRESH { "ok" } else { "old" });
    shown["city"] = json!(city.name);
    shown["fetched"] = json!(fetched);
    shown
}

#[cfg(test)]
mod tests;
