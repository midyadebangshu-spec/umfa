//! The money sums: a loan, saving every month, compound interest, tax and discount.

/// Money, to two places with commas between thousands
pub fn money(value: f64) -> String {
    let text = format!("{:.2}", value.abs());
    let (whole, part) = text.split_once('.').unwrap_or((&text, "00"));
    let sign = if value < 0.0 && text != "0.00" { "−" } else { "" };
    format!("{sign}{}.{part}", super::grouped(whole))
}

/// What was typed in a box: commas and spaces are fine, less than nothing is not
fn read(text: &str) -> Option<f64> {
    let plain: String = text.chars().filter(|c| !matches!(c, ',' | ' ' | '%')).collect();
    plain.parse().ok().filter(|v: &f64| (0.0..=1e15).contains(v))
}

/// The answer's lines, the one that matters first. Nothing while a box is still empty
pub fn work_out(kind: &str, boxes: &[&str]) -> Result<Vec<(&'static str, String)>, &'static str> {
    let wanted = match kind {
        "tax" | "discount" => 2,
        "loan" | "savings" => 3,
        "interest" => 4,
        _ => return Err("No such sum"),
    };
    if boxes.len() < wanted || boxes[..wanted].iter().any(|b| b.trim().is_empty()) {
        return Ok(Vec::new());
    }
    let figures: Vec<f64> = boxes[..wanted].iter().map(|b| read(b)).collect::<Option<_>>().ok_or("Use numbers of zero or more")?;
    let years_and_rate = |rate: f64, years: f64| {
        if rate > 1000.0 {
            Err("That rate is too high")
        } else if years <= 0.0 || years > 100.0 {
            Err("Use from 1 month to 100 years")
        } else {
            Ok(())
        }
    };
    let lines = match kind {
        "loan" => {
            let [amount, rate, years] = [figures[0], figures[1], figures[2]];
            years_and_rate(rate, years)?;
            let (monthly, months) = (rate / 1200.0, (years * 12.0).round().max(1.0));
            let payment = if monthly == 0.0 {
                amount / months
            } else {
                let grown = (1.0 + monthly).powf(months);
                amount * monthly * grown / (grown - 1.0)
            };
            vec![("Monthly payment", payment), ("Interest in all", payment * months - amount), ("Paid back in all", payment * months)]
        }
        "savings" => {
            let [each, rate, years] = [figures[0], figures[1], figures[2]];
            years_and_rate(rate, years)?;
            let (monthly, months) = (rate / 1200.0, (years * 12.0).round().max(1.0));
            // Paid in at the start of each month
            let total = if monthly == 0.0 { each * months } else { each * ((1.0 + monthly).powf(months) - 1.0) / monthly * (1.0 + monthly) };
            vec![("You will have", total), ("You put in", each * months), ("It earns", total - each * months)]
        }
        "interest" => {
            let [amount, rate, years, times] = [figures[0], figures[1], figures[2], figures[3]];
            years_and_rate(rate, years)?;
            if !(1.0..=365.0).contains(&times) {
                return Err("Interest is added 1 to 365 times a year");
            }
            let total = amount * (1.0 + rate / 100.0 / times).powf(times * years);
            vec![("Grows to", total), ("Interest earned", total - amount)]
        }
        "tax" => {
            let [amount, rate] = [figures[0], figures[1]];
            let share = rate / 100.0;
            let before = amount / (1.0 + share);
            vec![("With tax added", amount * (1.0 + share)), ("Tax added", amount * share), ("If tax is already in it, before tax", before), ("Tax inside it", amount - before)]
        }
        _ => {
            let [price, off] = [figures[0], figures[1]];
            if off > 100.0 {
                return Err("A discount is at most 100%");
            }
            vec![("You pay", price * (1.0 - off / 100.0)), ("You save", price * off / 100.0)]
        }
    };
    if lines.iter().any(|(_, v)| !v.is_finite() || v.abs() > 1e18) {
        return Err("Too large to work out");
    }
    Ok(lines.into_iter().map(|(name, value)| (name, money(value))).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn first(kind: &str, boxes: &[&str]) -> String {
        work_out(kind, boxes).unwrap()[0].1.clone()
    }

    #[test]
    fn works_the_money_sums() {
        assert_eq!(first("loan", &["100,000", "12", "1"]), "8,884.88");
        assert_eq!(first("loan", &["1200", "0", "1"]), "100.00");
        assert_eq!(first("savings", &["1000", "12", "1"]), "12,809.33");
        assert_eq!(first("interest", &["1000", "10", "2", "1"]), "1,210.00");
        assert_eq!(first("tax", &["100", "18"]), "118.00");
        assert_eq!(work_out("tax", &["118", "18"]).unwrap()[2].1, "100.00");
        assert_eq!(first("discount", &["500", "20%"]), "400.00");
    }

    #[test]
    fn waits_for_every_box_and_refuses_nonsense() {
        assert!(work_out("loan", &["1000", "", "1"]).unwrap().is_empty());
        for boxes in [["abc", "1", "1"], ["-5", "1", "1"], ["1000", "5", "0"], ["1000", "5", "500"]] {
            assert!(work_out("loan", &boxes).is_err(), "{boxes:?}");
        }
    }
}
