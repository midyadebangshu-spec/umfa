//! Unit conversion. Each unit is so many of its kind's base unit; temperature,
//! whose scales start in different places, has its own sum.
//! No currencies: their rates would have to be fetched.

use super::{grouped, written};

pub struct Kind {
    pub name: &'static str,
    /// Name and symbol, and how many of the base unit one of it is
    pub units: &'static [(&'static str, &'static str, f64)],
    /// Which two to offer first
    pub start: (usize, usize),
}

pub const KINDS: [Kind; 8] = [
    Kind { name: "Length", start: (3, 7), units: &[("Millimetres", "mm", 0.001), ("Centimetres", "cm", 0.01), ("Metres", "m", 1.0), ("Kilometres", "km", 1000.0),
        ("Inches", "in", 0.0254), ("Feet", "ft", 0.3048), ("Yards", "yd", 0.9144), ("Miles", "mi", 1609.344), ("Nautical miles", "nmi", 1852.0)] },
    Kind { name: "Weight", start: (2, 5), units: &[("Milligrams", "mg", 0.000_001), ("Grams", "g", 0.001), ("Kilograms", "kg", 1.0), ("Tonnes", "t", 1000.0),
        ("Ounces", "oz", 0.028_349_523_125), ("Pounds", "lb", 0.453_592_37), ("Stone", "st", 6.350_293_18)] },
    Kind { name: "Temperature", start: (0, 1), units: &[("Celsius", "°C", 1.0), ("Fahrenheit", "°F", 1.0), ("Kelvin", "K", 1.0)] },
    Kind { name: "Area", start: (2, 5), units: &[("Square centimetres", "cm²", 0.0001), ("Square metres", "m²", 1.0), ("Hectares", "ha", 10_000.0),
        ("Square kilometres", "km²", 1_000_000.0), ("Square feet", "ft²", 0.092_903_04), ("Acres", "ac", 4046.856_422_4), ("Square miles", "mi²", 2_589_988.110_336)] },
    Kind { name: "Volume", start: (1, 6), units: &[("Millilitres", "mL", 0.001), ("Litres", "L", 1.0), ("Cubic metres", "m³", 1000.0),
        ("Teaspoons (US)", "tsp", 0.004_928_921_593_75), ("Tablespoons (US)", "tbsp", 0.014_786_764_781_25), ("Cups (US)", "cup", 0.236_588_236_5),
        ("Gallons (US)", "gal", 3.785_411_784), ("Gallons (UK)", "gal UK", 4.546_09)] },
    Kind { name: "Speed", start: (1, 2), units: &[("Metres a second", "m/s", 1.0), ("Kilometres an hour", "km/h", 1.0 / 3.6), ("Miles an hour", "mph", 0.447_04), ("Knots", "kn", 1852.0 / 3600.0)] },
    Kind { name: "Time", start: (3, 2), units: &[("Milliseconds", "ms", 0.001), ("Seconds", "s", 1.0), ("Minutes", "min", 60.0), ("Hours", "h", 3600.0),
        ("Days", "d", 86_400.0), ("Weeks", "wk", 604_800.0), ("Years (365 days)", "yr", 31_536_000.0)] },
    Kind { name: "Data", start: (4, 3), units: &[("Bits", "bit", 0.125), ("Bytes", "B", 1.0), ("Kilobytes", "kB", 1e3), ("Megabytes", "MB", 1e6),
        ("Gigabytes", "GB", 1e9), ("Terabytes", "TB", 1e12), ("Kibibytes", "KiB", 1024.0), ("Mebibytes", "MiB", 1_048_576.0), ("Gibibytes", "GiB", 1_073_741_824.0)] },
];

/// Ten figures: enough for any measure, and no tail of rounding
fn shown(value: f64) -> String {
    grouped(&written(format!("{value:.9e}").parse().unwrap_or(value)))
}

fn celsius(value: f64, unit: usize) -> f64 {
    match unit {
        1 => (value - 32.0) * 5.0 / 9.0,
        2 => value - 273.15,
        _ => value,
    }
}

fn scale(celsius: f64, unit: usize) -> f64 {
    match unit {
        1 => celsius * 9.0 / 5.0 + 32.0,
        2 => celsius + 273.15,
        _ => celsius,
    }
}

/// What was typed, in another unit. Nothing while there is nothing to read yet
pub fn convert(kind: usize, from: usize, to: usize, typed: &str) -> Result<Option<String>, &'static str> {
    let kind_of = KINDS.get(kind).ok_or("No such unit")?;
    let (Some(one), Some(other)) = (kind_of.units.get(from), kind_of.units.get(to)) else { return Err("No such unit") };
    let plain: String = typed.chars().filter(|c| !matches!(c, ',' | ' ')).map(|c| if c == '−' { '-' } else { c }).collect();
    if matches!(plain.as_str(), "" | "-" | "." | "-.") {
        return Ok(None);
    }
    let value: f64 = plain.parse().ok().filter(|v: &f64| v.is_finite()).ok_or("Type a number")?;
    let result = if kind_of.name == "Temperature" {
        let middle = celsius(value, from);
        if middle < -273.15 - 1e-9 {
            return Err("That is colder than anything can be");
        }
        scale(middle, to)
    } else {
        value * one.2 / other.2
    };
    if !result.is_finite() {
        return Err("Too large to work out");
    }
    Ok(Some(shown(result)))
}

/// "1 km = 0.6213711922 mi", to say how the two stand
pub fn rate(kind: usize, from: usize, to: usize) -> String {
    let Some(kind_of) = KINDS.get(kind) else { return String::new() };
    let (Some(one), Some(other), Ok(Some(result))) = (kind_of.units.get(from), kind_of.units.get(to), convert(kind, from, to, "1")) else { return String::new() };
    format!("1 {} = {result} {}", one.1, other.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn first_two(kind: usize, typed: &str) -> String {
        let (from, to) = KINDS[kind].start;
        convert(kind, from, to, typed).unwrap().unwrap()
    }

    #[test]
    fn converts_between_units() {
        assert_eq!(convert(0, 7, 3, "1").unwrap().unwrap(), "1.609344");
        assert_eq!(first_two(1, "10"), "22.04622622");
        assert_eq!(first_two(2, "100"), "212");
        assert_eq!(convert(2, 1, 0, "−40").unwrap().unwrap(), "−40");
        assert_eq!(first_two(6, "2"), "120");
        assert_eq!(convert(7, 8, 1, "1").unwrap().unwrap(), "1,073,741,824");
    }

    #[test]
    fn every_unit_goes_there_and_back() {
        for (k, kind) in KINDS.iter().enumerate() {
            for to in 0..kind.units.len() {
                let there = convert(k, 0, to, "250").unwrap().unwrap();
                let back = convert(k, to, 0, &there).unwrap().unwrap();
                let back: f64 = back.replace(',', "").replace('−', "-").parse().unwrap();
                assert!((back - 250.0).abs() < 1e-4, "{} {}: {there} came back as {back}", kind.name, kind.units[to].0);
            }
            assert!(kind.start.0 < kind.units.len() && kind.start.1 < kind.units.len());
        }
    }

    #[test]
    fn waits_and_refuses() {
        assert_eq!(convert(0, 0, 1, "").unwrap(), None);
        assert_eq!(convert(0, 0, 1, "-").unwrap(), None);
        assert!(convert(0, 0, 1, "abc").is_err());
        assert!(convert(2, 2, 0, "-1").is_err());
        assert!(convert(0, 0, 99, "1").is_err());
    }
}
