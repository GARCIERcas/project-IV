//! S0 research dispositions. No value grants permission to run a workload.
#![forbid(unsafe_code)]
#![deny(missing_docs)]
pub mod staging;

/// A review finding scoped to a specific question and evidence set.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Verdict {
    /// The reviewed criteria hold within the stated scope.
    Go,
    /// Proceed only once the listed conditions are satisfied.
    ConditionalGo,
    /// The proposed approach fails a requirement.
    NoGo,
    /// A necessary prerequisite is missing.
    Blocked,
    /// Evidence is insufficient to evaluate the claim.
    Unverified,
}

#[cfg(test)]
mod tests {
    use super::Verdict::*;

    #[test]
    fn findings_remain_distinct() {
        let findings = [Go, ConditionalGo, NoGo, Blocked, Unverified];
        for (index, finding) in findings.iter().enumerate() {
            assert!(!findings[..index].contains(finding));
        }
    }
}
