//! Whole numbers in base 16, 10, 8 or 2, of 8 to 64 bits, with the operations on
//! their bits. What is typed is kept as numbers and signs, so changing the base
//! rewrites it. Numbers that do not fit wrap round, as they do in a program.

use super::{grouped, Done, Problem};

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Sign {
    Or,
    Xor,
    And,
    Left,
    Right,
    Add,
    Take,
    Times,
    Divide,
    Remainder,
}

/// How tightly each binds, loosest first, as in C
const ORDER: [&[Sign]; 6] = [&[Sign::Or], &[Sign::Xor], &[Sign::And], &[Sign::Left, Sign::Right], &[Sign::Add, Sign::Take], &[Sign::Times, Sign::Divide, Sign::Remainder]];
const SIGNS: [(Sign, &str); 10] = [(Sign::Or, "OR"), (Sign::Xor, "XOR"), (Sign::And, "AND"), (Sign::Left, "<<"), (Sign::Right, ">>"),
    (Sign::Add, "+"), (Sign::Take, "−"), (Sign::Times, "×"), (Sign::Divide, "÷"), (Sign::Remainder, "mod")];

#[derive(Debug, PartialEq, Clone, Copy)]
enum Piece {
    Number(u64),
    Between(Sign),
    Not,
    Minus,
    Open,
    Close,
}

pub struct Programmer {
    typed: Vec<Piece>,
    pub tape: Vec<Done>,
    /// The number behind each line of the tape, whatever base it was written in
    kept: Vec<u64>,
    /// 16, 10, 8 or 2
    pub base: u32,
    /// 8, 16, 32 or 64
    pub bits: u32,
    pub problem: Option<Problem>,
    answered: bool,
}

impl Default for Programmer {
    fn default() -> Self {
        Programmer { typed: Vec::new(), tape: Vec::new(), kept: Vec::new(), base: 10, bits: 64, problem: None, answered: false }
    }
}

impl Programmer {
    fn mask(&self) -> u64 {
        u64::MAX >> (64 - self.bits)
    }

    /// The bits read as a number that may be below zero
    fn signed(&self, value: u64) -> i64 {
        ((value << (64 - self.bits)) as i64) >> (64 - self.bits)
    }

    /// A number as written in a base. Only base 10 shows a minus
    pub fn written(&self, value: u64, base: u32) -> String {
        let plain = match base {
            16 => format!("{value:X}"),
            8 => format!("{value:o}"),
            2 => format!("{value:b}"),
            _ => return grouped(&self.signed(value).to_string()).replace('-', "−"),
        };
        if base == 8 {
            return plain;
        }
        // In fours, from the right
        let length = plain.len();
        plain.chars().enumerate().flat_map(|(i, c)| (i > 0 && (length - i) % 4 == 0).then_some(' ').into_iter().chain([c])).collect()
    }

    /// The sum as typed, in the base chosen
    pub fn sum(&self) -> String {
        let words: Vec<String> = self.typed.iter().map(|piece| match *piece {
            Piece::Number(n) => self.written(n, self.base),
            Piece::Between(sign) => format!(" {} ", SIGNS.iter().find(|(s, _)| *s == sign).map_or("", |(_, w)| w)),
            Piece::Not => "NOT ".into(),
            Piece::Minus => "−".into(),
            Piece::Open => "(".into(),
            Piece::Close => ")".into(),
        }).collect();
        words.concat()
    }

    fn after_value(&self) -> bool {
        matches!(self.typed.last(), Some(Piece::Number(_) | Piece::Close))
    }

    fn open(&self) -> usize {
        self.typed.iter().filter(|p| **p == Piece::Open).count().saturating_sub(self.typed.iter().filter(|p| **p == Piece::Close).count())
    }

    /// What it comes to: the value shown in all four bases
    pub fn value(&self) -> Result<u64, Problem> {
        let mut at = 0;
        let value = self.level(0, &mut at, 0)?;
        if at == self.typed.len() { Ok(value) } else { Err(Problem::Unfinished) }
    }

    fn level(&self, order: usize, at: &mut usize, depth: u32) -> Result<u64, Problem> {
        if order == ORDER.len() {
            return self.one(at, depth);
        }
        let mut total = self.level(order + 1, at, depth)?;
        while let Some(Piece::Between(sign)) = self.typed.get(*at).copied() {
            if !ORDER[order].contains(&sign) {
                break;
            }
            *at += 1;
            let next = self.level(order + 1, at, depth)?;
            let by = u32::try_from(next).unwrap_or(u32::MAX);
            total = self.mask() & match sign {
                Sign::Or => total | next,
                Sign::Xor => total ^ next,
                Sign::And => total & next,
                Sign::Left => if by < self.bits { total << by } else { 0 },
                // Keeps the sign, as for a signed number
                Sign::Right => (self.signed(total) >> by.min(63)) as u64,
                Sign::Add => total.wrapping_add(next),
                Sign::Take => total.wrapping_sub(next),
                Sign::Times => total.wrapping_mul(next),
                Sign::Divide | Sign::Remainder => {
                    let (a, b) = (self.signed(total), self.signed(next));
                    if b == 0 {
                        return Err(Problem::DividedByZero);
                    }
                    (if sign == Sign::Divide { a.wrapping_div(b) } else { a.wrapping_rem(b) }) as u64
                }
            };
        }
        Ok(total)
    }

    fn one(&self, at: &mut usize, depth: u32) -> Result<u64, Problem> {
        if depth > 64 {
            return Err(Problem::NoAnswer);
        }
        let piece = self.typed.get(*at).copied();
        *at += 1;
        match piece {
            Some(Piece::Number(n)) => Ok(n),
            Some(Piece::Not) => Ok(!self.one(at, depth + 1)? & self.mask()),
            Some(Piece::Minus) => Ok(self.one(at, depth + 1)?.wrapping_neg() & self.mask()),
            Some(Piece::Open) => {
                let value = self.level(0, at, depth + 1)?;
                match self.typed.get(*at) {
                    Some(Piece::Close) => *at += 1,
                    // Left open at the end, it is closed
                    None => {}
                    _ => return Err(Problem::Unfinished),
                }
                Ok(value)
            }
            _ => Err(Problem::Unfinished),
        }
    }

    pub fn press(&mut self, key: &str) {
        self.problem = None;
        match key {
            "=" => return self.equals(),
            "base16" => return self.base = 16,
            "base10" => return self.base = 10,
            "base8" => return self.base = 8,
            "base2" => return self.base = 2,
            "bits" => return self.narrow(),
            _ => {}
        }
        let digit = (key.len() == 1).then(|| key.chars().next().and_then(|c| c.to_digit(self.base))).flatten();
        let starts_afresh = digit.is_some() || matches!(key, "(" | "( )" | "NOT");
        if self.answered && starts_afresh && key != "NOT" {
            self.typed.clear();
        }
        let after_value = self.after_value();
        let before = self.typed.clone();
        if let Some(digit) = digit {
            let most = if self.base == 10 { self.mask() >> 1 } else { self.mask() };
            match self.typed.last_mut() {
                Some(Piece::Number(n)) => {
                    if let Some(longer) = n.checked_mul(self.base.into()).and_then(|v| v.checked_add(digit.into())).filter(|&v| v <= most) {
                        *n = longer;
                    }
                }
                Some(Piece::Close) => self.typed.extend([Piece::Between(Sign::Times), Piece::Number(digit.into())]),
                _ => self.typed.push(Piece::Number(digit.into())),
            }
        } else if let Some(&(sign, _)) = SIGNS.iter().find(|(_, word)| *word == key) {
            if after_value {
                self.typed.push(Piece::Between(sign));
            } else if sign == Sign::Take {
                self.typed.push(Piece::Minus);
            } else if matches!(self.typed.last(), Some(Piece::Between(_))) {
                *self.typed.last_mut().expect("a sign") = Piece::Between(sign);
            }
        } else {
            match key {
                "clear" => self.typed.clear(),
                "back" => match self.typed.last_mut() {
                    Some(Piece::Number(n)) if *n >= u64::from(self.base) => *n /= u64::from(self.base),
                    _ => {
                        self.typed.pop();
                    }
                },
                // In front of the answer or the number just typed
                "NOT" => match self.typed.last().copied() {
                    Some(Piece::Number(n)) => {
                        let last = self.typed.len() - 1;
                        self.typed.splice(last.., [Piece::Not, Piece::Number(n)]);
                    }
                    Some(Piece::Close) => {}
                    _ => self.typed.push(Piece::Not),
                },
                "( )" if after_value && self.open() > 0 => self.typed.push(Piece::Close),
                ")" if after_value && self.open() > 0 => self.typed.push(Piece::Close),
                "( )" | "(" if !after_value => self.typed.push(Piece::Open),
                "( )" => self.typed.extend([Piece::Between(Sign::Times), Piece::Open]),
                _ => {}
            }
        }
        if self.typed.len() > 80 {
            self.typed = before.clone();
        }
        if self.typed != before {
            self.answered = false;
        }
    }

    fn equals(&mut self) {
        if self.answered || self.typed.is_empty() {
            return;
        }
        match self.value() {
            Ok(value) => {
                let done = Done { sum: self.sum(), answer: self.written(value, self.base) };
                if done.sum != done.answer {
                    self.tape.push(done);
                    self.kept.push(value);
                }
                if self.tape.len() > 50 {
                    self.tape.remove(0);
                    self.kept.remove(0);
                }
                self.typed = vec![Piece::Number(value)];
                self.answered = true;
            }
            Err(problem) => self.problem = Some(problem),
        }
    }

    /// Fewer bits cut the top off; after 8 comes 64 again
    fn narrow(&mut self) {
        self.bits = if self.bits == 8 { 64 } else { self.bits / 2 };
        let mask = self.mask();
        for piece in &mut self.typed {
            if let Piece::Number(n) = piece {
                *n &= mask;
            }
        }
    }

    pub fn reuse(&mut self, index: usize) {
        let Some(&kept) = self.kept.get(index) else { return };
        let value = kept & self.mask();
        self.problem = None;
        if self.answered {
            self.typed.clear();
        } else if self.after_value() {
            self.typed.push(Piece::Between(Sign::Times));
        }
        self.typed.push(Piece::Number(value));
        self.answered = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after(keys: &str) -> Programmer {
        let mut calculator = Programmer::default();
        for key in keys.split(' ') {
            calculator.press(if key == "()" { "( )" } else { key });
        }
        calculator
    }

    fn answer(keys: &str) -> String {
        let calculator = after(keys);
        calculator.value().map(|v| calculator.written(v, calculator.base)).unwrap_or_else(|p| p.words().into())
    }

    #[test]
    fn works_on_bits_in_the_order_of_c() {
        assert_eq!(answer("1 2 AND 1 0"), "8");
        assert_eq!(answer("1 OR 2 XOR 3 AND 1"), "3");
        assert_eq!(answer("1 << 4 + 1"), "32");
        assert_eq!(answer("() 1 + 2 () × 3"), "9");
        assert_eq!(answer("7 mod 4"), "3");
        assert_eq!(answer("NOT 0"), "−1");
        assert_eq!(answer("− 8 >> 1"), "−4");
        assert_eq!(answer("1 ÷ 0"), "Cannot divide by zero");
    }

    #[test]
    fn rewrites_the_sum_in_another_base() {
        let mut calculator = after("2 5 5 + 1");
        calculator.press("base16");
        assert_eq!(calculator.sum(), "FF + 1");
        calculator.press("base2");
        assert_eq!(calculator.sum(), "1111 1111 + 1");
        calculator.press("base10");
        assert_eq!(calculator.sum(), "255 + 1");
    }

    #[test]
    fn wraps_round_at_its_width() {
        let mut calculator = after("base16 F F");
        for _ in 0..3 {
            calculator.press("bits");
        }
        assert_eq!(calculator.bits, 8);
        assert_eq!(calculator.written(calculator.value().unwrap(), 10), "−1");
        // No room for another figure
        calculator.press("F");
        assert_eq!(calculator.sum(), "FF");
        calculator.press("+");
        calculator.press("2");
        calculator.press("=");
        assert_eq!(calculator.sum(), "1");
    }

    #[test]
    fn takes_an_answer_from_the_tape() {
        let mut calculator = after("base16 A × A =");
        calculator.press("base10");
        calculator.press("1");
        calculator.press("+");
        calculator.reuse(0);
        assert_eq!(calculator.sum(), "1 + 100");
    }
}
