//! Performance timing for Typst.

/// Creates a timing scope around an expression.
///
/// The output of the expression is returned.
///
/// The scope will be named `name` and will have the span `span`. The span is
/// optional.
///
/// ## Example
///
/// ```rs
/// // With a scope name and span.
/// timed!(
///     "my scope",
///     span = Span::detached(),
///     std::thread::sleep(std::time::Duration::from_secs(1)),
/// );
///
/// // With a scope name and no span.
/// timed!(
///     "my scope",
///     std::thread::sleep(std::time::Duration::from_secs(1)),
/// );
/// ```
#[macro_export]
macro_rules! timed {
    ($name:expr, span = $span:expr, $body:expr $(,)?) => {{
        let __scope = $crate::TimingScope::with_span($name, Some($span));
        $body
    }};
    ($name:expr, $body:expr $(,)?) => {{
        let __scope = $crate::TimingScope::new($name);
        $body
    }};
}

#[cfg(feature = "timing")]
mod enabled;
#[cfg(feature = "timing")]
pub use enabled::*;

// The instrumentation macro expands in other crates. Keep its scope API
// available so the compiler can erase instrumentation without a timer.
#[cfg(not(feature = "timing"))]
pub struct TimingScope;

#[cfg(not(feature = "timing"))]
impl TimingScope {
    #[inline]
    pub fn new(_: &'static str) -> Option<Self> {
        None
    }

    #[inline]
    pub fn with_span(_: &'static str, _: Option<std::num::NonZeroU64>) -> Option<Self> {
        None
    }
}
