//! Turns of the wheel over a bar, added up into whole notches.

/// How close to a whole number of notches the turns must add up to for
/// it to count, since fractions such as tenths do not add up exactly.
const SLACK: f64 = 1e-3;

/// The fraction of a notch the wheel has turned over one bar and not
/// switched for yet.
///
/// A wheel reports a notch at a time, a flick several a few
/// milliseconds apart, and a high-resolution wheel or a touchpad a
/// stream of fractions of one. Each whole notch switches as the turn that
/// completes it comes, so nothing waits for the wheel to go quiet, and a
/// flick switches once for each notch it turned. Fractions add up for as
/// long as the wheel goes the same way, however slowly they come.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct WheelSteps {
    /// The notches turned and not switched for yet, down or right
    /// positive, less than one either way.
    notches: f64,
}

impl WheelSteps {
    /// The most whole steps one turn completes, either way. No wheel turns
    /// this far in one report, so what a report turns past it is dropped,
    /// and what a turn asks for stays bounded whatever a platform reports.
    pub const MOST: i32 = 16;

    /// Adds a turn of `notches`, and returns the whole steps it completes:
    /// positive down or right, negative up or left. A turn that is not a
    /// number is left out, and one that goes the other way drops the
    /// fraction left over. It completes [`MOST`](Self::MOST) steps at the
    /// most: a turn past that drops the rest, the fraction left over
    /// included.
    pub fn turn(&mut self, notches: f32) -> i32 {
        if !notches.is_finite() {
            return 0;
        }
        let notches = f64::from(notches);
        if notches * self.notches < 0.0 {
            self.notches = 0.0;
        }
        self.notches += notches;
        let steps = (self.notches + self.notches.signum() * SLACK).trunc();
        let most = f64::from(Self::MOST);
        if (self.notches.abs() - most) > SLACK {
            self.notches = 0.0;
            return (most * steps.signum()) as i32;
        }
        self.notches -= steps;
        // What is left of a completed step within the slack is rounding.
        if steps != 0.0 && self.notches.abs() < SLACK {
            self.notches = 0.0;
        }
        steps as i32
    }

    /// Forgets the fraction left over.
    pub fn clear(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
#[path = "tests/wheel_tests.rs"]
mod tests;
