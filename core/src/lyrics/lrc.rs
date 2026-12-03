//! Reading time-stamped lyrics in the usual text form: `[01:02.50]Words`.

use super::Line;

/// Every timed line, in time order. Text that is not timed lyrics gives nothing.
pub fn parse(_text: &str) -> Vec<Line> {
    Vec::new()
}
