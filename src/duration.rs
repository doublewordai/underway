use std::time::Duration;

use jiff::{Span, SpanRelativeTo};

// Queue timeouts and delays are elapsed durations. Preserve Jiff 0.1's
// fixed-length day semantics when converting them with Jiff 0.2.
pub(crate) fn span_to_duration(span: Span) -> Result<Duration, jiff::Error> {
    // Jiff 0.1 rejected non-zero weeks, months and years. The explicit
    // day marker also permits weeks, so retain the former restriction.
    if span.get_weeks() != 0 {
        return Duration::try_from(span);
    }
    span.to_duration(SpanRelativeTo::days_are_24_hours())?
        .try_into()
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use jiff::ToSpan;

    use super::span_to_duration;

    #[test]
    fn days_are_fixed_elapsed_durations() {
        assert_eq!(
            span_to_duration(1.day()).unwrap(),
            Duration::from_secs(86_400)
        );
        assert_eq!(
            span_to_duration(8.days()).unwrap(),
            Duration::from_secs(8 * 86_400)
        );
    }

    #[test]
    fn subsecond_precision_is_preserved() {
        assert_eq!(span_to_duration(0.seconds()).unwrap(), Duration::ZERO);
        assert_eq!(
            span_to_duration(1.second().nanoseconds(123)).unwrap(),
            Duration::new(1, 123)
        );
    }

    #[test]
    fn negative_and_calendar_durations_are_rejected() {
        assert!(span_to_duration((-1).second()).is_err());
        assert!(span_to_duration(1.week()).is_err());
        assert!(span_to_duration(1.month()).is_err());
        assert!(span_to_duration(1.year()).is_err());
    }
}
