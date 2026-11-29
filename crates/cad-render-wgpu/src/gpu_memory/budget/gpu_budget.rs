#![allow(unused_imports, unused_macros)]
use super::*;

/// The GPU memory budget policy: a cap and the fraction of it at which staging is
/// refused.
///
/// Both fields are plain configuration so a host can construct one without wgpu
/// types. [`Default`] is [`GpuBudget::uncapped`]: with no evidence about VRAM there
/// is deliberately no default cap.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GpuBudget {
    /// The cap in bytes. `None` means **no cap**: either explicitly (an opt-out)
    /// or because no VRAM probe answered. The renderer then allocates until the
    /// device or the driver refuses, which is exactly what
    /// [`super::super::GpuMemorySource`] says about the numbers it reports.
    pub cap_bytes: Option<u64>,
    /// The fraction of the cap at which a staging request is refused, in
    /// `(0, 1]`. Default `1.0`.
    ///
    /// A value below 1 keeps headroom: the renderer refuses once the resident
    /// scene plus the request would cross `cap × refuse_at`, so the last part of
    /// the cap is never used at upload time. Non-finite or non-positive values are
    /// clamped to `1.0` (documented, not silently multiplied into the cap).
    pub refuse_at: f32,
}
impl Default for GpuBudget {
    fn default() -> Self {
        Self::uncapped()
    }
}
impl GpuBudget {
    /// An uncapped policy (never refuses on the renderer's own account).
    pub const fn uncapped() -> Self {
        Self {
            cap_bytes: None,
            refuse_at: 1.0,
        }
    }

    /// The same policy with a different cap.
    pub const fn with_cap(self, cap_bytes: Option<u64>) -> Self {
        Self { cap_bytes, ..self }
    }

    /// The same policy with a different refusal fraction.
    pub const fn with_refuse_at(self, refuse_at: f32) -> Self {
        Self { refuse_at, ..self }
    }

    /// Resolve the policy from the environment: [`GPU_BUDGET_ENV`] when it is set
    /// and parseable, [`GpuBudget::uncapped`] otherwise.
    ///
    /// This is the **low-level** shape: it has no VRAM evidence, so unset means
    /// "no cap" ([`GpuBudgetConfig::from_env`] + [`GpuBudgetConfig::resolve`] is the
    /// percentage-aware path). A malformed value is reported on stderr and ignored —
    /// an invalid override must not silently look applied, and the resulting policy
    /// is still uncapped rather than a guessed number.
    pub fn from_env() -> Self {
        Self::resolve(std::env::var(GPU_BUDGET_ENV).ok().as_deref())
    }

    /// [`GpuBudget::from_env`] over an explicit value, so the parsing rules are
    /// unit-testable without touching the process environment.
    ///
    /// * `None` (unset) → [`GpuBudget::uncapped`];
    /// * `""` or a non-numeric value → [`GpuBudget::uncapped`], with a stderr note;
    /// * `"0"` → [`GpuBudget::uncapped`] (an explicit opt-out);
    /// * `"<n>"` MiB → `n × 1 MiB`, or [`GpuBudget::uncapped`] with a stderr note if
    ///   the multiplication overflows.
    pub fn resolve(raw: Option<&str>) -> Self {
        let Some(raw) = raw else {
            return Self::uncapped();
        };
        match parse_budget_mib(raw) {
            Ok(Some(bytes)) => Self::uncapped().with_cap(Some(bytes)),
            Ok(None) => Self::uncapped(),
            Err(reason) => {
                eprintln!(
                    "yacr: ignoring {GPU_BUDGET_ENV}={raw:?}: {reason}; \
                     running without an explicit GPU byte cap"
                );
                Self::uncapped()
            }
        }
    }

    /// The byte threshold a staging request is compared against, or `None` when
    /// the policy is uncapped.
    ///
    /// `refuse_at` is clamped to `(0, 1]`: non-finite, zero and negative values
    /// mean "refuse at the cap" rather than a nonsense threshold, and a value
    /// above 1 would promise memory the cap does not cover.
    pub fn effective_limit_bytes(&self) -> Option<u64> {
        let cap = self.cap_bytes?;
        let fraction = if self.refuse_at.is_finite() && self.refuse_at > 0.0 {
            f64::from(self.refuse_at.min(1.0))
        } else {
            1.0
        };
        Some((cap as f64 * fraction) as u64)
    }

    /// Whether `requested` more bytes on top of `used` would be refused.
    pub fn would_exceed(&self, used: u64, requested: u64) -> bool {
        self.effective_limit_bytes()
            .is_some_and(|limit| used.saturating_add(requested) > limit)
    }
}
/// Parse [`GPU_BUDGET_ENV`]'s value: `Ok(Some(bytes))`, `Ok(None)` for the
/// explicit disable, `Err(reason)` when the value is not usable.
pub(crate) fn parse_budget_mib(raw: &str) -> Result<Option<u64>, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("the value is empty".to_string());
    }
    let mib: u64 = trimmed
        .parse()
        .map_err(|_| "expected a whole number of MiB".to_string())?;
    if mib == 0 {
        return Ok(None);
    }
    mib.checked_mul(MIB)
        .map(Some)
        .ok_or_else(|| "the value is too large to be expressed in bytes".to_string())
}
