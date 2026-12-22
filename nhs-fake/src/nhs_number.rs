use crate::Fake;
use crate::rng::Rng;

/// Serial numbers after the `999` prefix.
const SERIALS: u32 = 1_000_000;
/// Shares no factor with [`SERIALS`], so stepping by it visits every serial.
const STEP: u32 = 611_953;

impl Fake {
    /// Fake NHS numbers: ten digits, starting `999`, with a valid modulus 11
    /// check digit. No number repeats, and there are about 909,000 in all.
    pub fn nhs_numbers(&self) -> NhsNumbers {
        let start = Rng::new(self.seed, 1, 0).below(u64::from(SERIALS)) as u32;
        NhsNumbers {
            next: start,
            remaining: SERIALS,
        }
    }
}

/// Iterator returned by [`Fake::nhs_numbers`].
#[derive(Debug, Clone)]
pub struct NhsNumbers {
    next: u32,
    remaining: u32,
}

impl Iterator for NhsNumbers {
    type Item = String;

    fn next(&mut self) -> Option<String> {
        while self.remaining > 0 {
            let serial = self.next;
            self.next = (self.next + STEP) % SERIALS;
            self.remaining -= 1;
            let stem = format!("999{serial:06}");
            if let Some(check) = check_digit(&stem) {
                return Some(format!("{stem}{check}"));
            }
        }
        None
    }
}

/// The modulus 11 check digit for nine digits; `None` if there is none.
fn check_digit(stem: &str) -> Option<u32> {
    let sum: u32 = stem
        .bytes()
        .zip((2..=10).rev())
        .map(|(b, weight)| u32::from(b - b'0') * weight)
        .sum();
    match 11 - sum % 11 {
        11 => Some(0),
        10 => None,
        digit => Some(digit),
    }
}
