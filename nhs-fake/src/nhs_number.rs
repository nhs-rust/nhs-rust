use crate::Fake;
use crate::rng::Rng;
use nhs_core::NhsNumber;

/// Serial numbers after the `999` prefix.
const SERIALS: u32 = 1_000_000;
/// Shares no factor with [`SERIALS`], so stepping by it visits every serial.
const STEP: u32 = 611_953;

impl Fake {
    /// How many different numbers [`Fake::nhs_numbers`] gives, for every seed.
    pub const NHS_NUMBER_COUNT: usize = 909_091;

    /// Fake NHS numbers: ten digits, starting `999`, with a valid modulus 11
    /// check digit. No number repeats, and there are
    /// [`NHS_NUMBER_COUNT`](Fake::NHS_NUMBER_COUNT) in all.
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
            if let Some(check) = NhsNumber::check_digit(&stem) {
                return Some(format!("{stem}{check}"));
            }
        }
        None
    }
}
