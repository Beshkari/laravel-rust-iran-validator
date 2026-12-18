use super::{
    DatasetVersion,
    operator_data::{MOBILE_PREFIXES, OPERATOR_ASSIGNMENTS},
};
use crate::Locale;
use crate::normalization::{Format, canonicalize, iranian_phone_nsn};

/// Version of the bundled numbering plan and operator attributions.
pub const MOBILE_DATASET: DatasetVersion = DatasetVersion {
    version: "1.0.0",
    reviewed_on: "2026-12-18",
};

/// Bilingual metadata for an originally assigned mobile operator.
#[derive(Debug, PartialEq, Eq)]
pub struct Operator {
    /// Stable, machine-readable registry ID.
    pub id: &'static str,
    /// English operator name.
    pub english_name: &'static str,
    /// Persian operator name.
    pub persian_name: &'static str,
}

impl Operator {
    /// Returns the original operator's name in the requested language.
    #[must_use]
    pub const fn name(&self, locale: Locale) -> &'static str {
        match locale {
            Locale::English => self.english_name,
            Locale::Persian => self.persian_name,
        }
    }
}

/// A documented prefix-to-operator assignment.
#[derive(Debug, PartialEq, Eq)]
pub struct OperatorAssignment {
    /// National significant prefix, with no trunk or country code.
    pub prefix: &'static str,
    /// Operator originally associated with the prefix.
    pub operator: &'static Operator,
    /// Indicates attribution to a historical regional or legacy operator.
    pub historical: bool,
}

/// A prefix in the bundled mobile numbering plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MobileAllocation {
    /// The matching plan prefix, with no trunk or country code.
    pub plan_prefix: &'static str,
    /// The most specific documented original assignment, when known.
    pub assignment: Option<&'static OperatorAssignment>,
}

impl MobileAllocation {
    /// Returns the original operator recorded for the range, when known.
    ///
    /// Number portability means the subscriber may now use a different operator.
    #[must_use]
    pub fn original_operator(self) -> Option<&'static Operator> {
        self.assignment.map(|assignment| assignment.operator)
    }
}

/// Lookup service backed by the bundled numbering plan and assignment data.
#[derive(Debug, Default, Clone, Copy)]
pub struct OperatorRegistry;

impl OperatorRegistry {
    /// Classifies a national prefix, with optional Iranian dialing prefix.
    ///
    /// A prefix too short to match a plan range returns `None`. A broader plan
    /// prefix may match without a specific operator assignment.
    #[must_use]
    pub fn by_prefix(&self, input: &str) -> Option<MobileAllocation> {
        let digits = canonicalize(input, Format::Mobile).ok()?;
        let national = iranian_phone_nsn(&digits, Format::Mobile, 2..=10).ok()?;
        classify_nsn(national)
    }

    /// Classifies a complete Iranian mobile number.
    ///
    /// Returns `None` if malformed or outside the plan. A valid plan range can
    /// have an unknown operator. This lookup cannot resolve ported numbers.
    #[must_use]
    pub fn by_number(&self, input: &str) -> Option<MobileAllocation> {
        let digits = canonicalize(input, Format::Mobile).ok()?;
        let national = iranian_phone_nsn(&digits, Format::Mobile, 10..=10).ok()?;
        classify_nsn(national)
    }

    /// Returns the documented prefix-to-operator assignments in the snapshot.
    #[must_use]
    pub const fn assignments(&self) -> &'static [OperatorAssignment] {
        OPERATOR_ASSIGNMENTS
    }
}

pub(crate) fn mobile_plan_prefix(national: &str) -> Option<&'static str> {
    longest_prefix(national, MOBILE_PREFIXES, |prefix| prefix).copied()
}

pub(crate) fn classify_nsn(national: &str) -> Option<MobileAllocation> {
    let plan_prefix = mobile_plan_prefix(national)?;
    Some(MobileAllocation {
        plan_prefix,
        assignment: original_assignment(national),
    })
}

pub(crate) fn original_assignment(national: &str) -> Option<&'static OperatorAssignment> {
    longest_prefix(national, OPERATOR_ASSIGNMENTS, |assignment| {
        assignment.prefix
    })
}

fn longest_prefix<T>(
    national: &str,
    entries: &'static [T],
    prefix: impl Fn(&T) -> &'static str,
) -> Option<&'static T> {
    for width in (2..=national.len().min(5)).rev() {
        let candidate = national.get(..width)?;
        if let Ok(index) = entries.binary_search_by(|entry| prefix(entry).cmp(candidate)) {
            return Some(&entries[index]);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefix_tables_fit_the_lookup_and_are_sorted() {
        assert!(MOBILE_PREFIXES.is_sorted_by(|left, right| left < right));
        assert!(OPERATOR_ASSIGNMENTS.is_sorted_by(|left, right| left.prefix < right.prefix));
        for prefix in MOBILE_PREFIXES {
            assert!((2..=5).contains(&prefix.len()));
            assert_eq!(mobile_plan_prefix(prefix), Some(*prefix));
        }
        for assignment in OPERATOR_ASSIGNMENTS {
            assert!((2..=5).contains(&assignment.prefix.len()));
            assert_eq!(original_assignment(assignment.prefix), Some(assignment));
        }
    }
}
