//! Versioned, offline bank and mobile numbering reference data.

mod bank;
mod bank_data;
mod operator;
mod operator_data;

pub use bank::{BANK_DATASET, Bank, BankRegistry, BankStatus};
pub(crate) use bank::{bank_for_card_prefix, bank_for_iban_code};
pub use operator::{
    MOBILE_DATASET, MobileAllocation, Operator, OperatorAssignment, OperatorRegistry,
};
pub(crate) use operator::{mobile_plan_prefix, original_assignment};

/// Version and review date of a bundled dataset.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DatasetVersion {
    /// Version of this crate's curated dataset.
    pub version: &'static str,
    /// Date the source material was reviewed, in ISO 8601 format.
    pub reviewed_on: &'static str,
}
