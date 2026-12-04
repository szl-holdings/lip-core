//! Typed mirrors of upstream version-pinned connector bundle metadata
//! (library-card fields) plus validation.
//!
//! Observed source: PolymathicAI/AI-Mindmeld connector manifest/card
//! template at upstream commit `9af4696c`. Field names mirror the SZL
//! reference manifest (`lip_interp.py::ConnectorManifest`). Derived,
//! not verified against upstream parsing.

use crate::exact_sum::fsum;

/// Validation failure kinds for connector metadata (fail-closed).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ManifestError {
    /// `write_rule` must be exactly `interp_v1` (this crate's scope).
    WrongWriteRule { got: String },
    /// `write_layers` must be non-empty.
    EmptyWriteLayers,
    /// `alpha` must be empty or match `write_layers` length.
    AlphaArity { alpha: usize, write_layers: usize },
    /// Revisions must be pinned; mutable `main` is rejected fail-closed.
    UnpinnedRevision { field: &'static str },
    /// Matrix/argument dimension mismatch in `ConnectorEntryMap::forward`.
    DimensionMismatch { expected: usize, got: usize },
}

/// One affine map kind: `delta = W z + b` on the pooled standardized input.
///
/// Observed upstream: `W` is `(d_model, d_in)`, `b` is `d_model`; weight
/// decay applies to `W` only ("pressure toward delta = b").
#[derive(Debug, Clone, PartialEq)]
pub struct ConnectorEntryMap {
    /// Row-major `(d_model, d_in)` matrix.
    pub w: Vec<Vec<f64>>,
    /// Bias, length `d_model`.
    pub b: Vec<f64>,
}

impl ConnectorEntryMap {
    /// Forward pass `delta = W z + b` with exact summation per row,
    /// mirroring the reference mirror's `math.fsum` row sums.
    pub fn forward(&self, z: &[f64]) -> Result<Vec<f64>, ManifestError> {
        if self.b.len() != self.w.len() {
            return Err(ManifestError::DimensionMismatch {
                expected: self.w.len(),
                got: self.b.len(),
            });
        }
        let mut out = Vec::with_capacity(self.w.len());
        for (row, &bi) in self.w.iter().zip(self.b.iter()) {
            if row.len() != z.len() {
                return Err(ManifestError::DimensionMismatch {
                    expected: row.len(),
                    got: z.len(),
                });
            }
            let products: Vec<f64> = row.iter().zip(z.iter()).map(|(&wi, &zi)| wi * zi).collect();
            out.push(fsum(&products) + bi);
        }
        Ok(out)
    }
}

/// Minimal typed mirror of an upstream version-pinned connector bundle.
#[derive(Debug, Clone, PartialEq)]
pub struct ConnectorManifest {
    pub name: String,
    pub write_rule: String,
    pub kind: String,
    pub specialist: String,
    pub specialist_revision: String,
    pub receiver: String,
    pub receiver_revision: String,
    pub aimm_revision: String,
    pub write_layers: Vec<String>,
    pub alpha: Vec<f64>,
    /// Free-form pinned checksums (e.g. sha256 of bundle files).
    pub checksums: Vec<(String, String)>,
}

impl ConnectorManifest {
    /// Fail-closed validation, mirroring the reference mirror:
    /// `write_rule` must be `interp_v1`, `write_layers` non-empty,
    /// `alpha` empty or matching `write_layers` length, and every
    /// revision pinned (no mutable `main`).
    pub fn validate(&self) -> Result<(), ManifestError> {
        if self.write_rule != crate::interp::WRITE_RULE {
            return Err(ManifestError::WrongWriteRule {
                got: self.write_rule.clone(),
            });
        }
        if self.write_layers.is_empty() {
            return Err(ManifestError::EmptyWriteLayers);
        }
        if !self.alpha.is_empty() && self.alpha.len() != self.write_layers.len() {
            return Err(ManifestError::AlphaArity {
                alpha: self.alpha.len(),
                write_layers: self.write_layers.len(),
            });
        }
        for (field, rev) in [
            ("specialist_revision", &self.specialist_revision),
            ("receiver_revision", &self.receiver_revision),
            ("aimm_revision", &self.aimm_revision),
        ] {
            if rev.is_empty() {
                return Err(ManifestError::UnpinnedRevision { field });
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest_fixture() -> ConnectorManifest {
        ConnectorManifest {
            name: "study/example".into(),
            write_rule: "interp_v1".into(),
            kind: "affine".into(),
            specialist: "example-specialist".into(),
            specialist_revision: "1.0.0".into(),
            receiver: "example-host".into(),
            receiver_revision: "1.0.0".into(),
            aimm_revision: "9af4696c".into(),
            write_layers: vec!["layer-3".into()],
            alpha: vec![0.5],
            checksums: vec![("bundle.tar.sha256".into(), "deadbeef".into())],
        }
    }

    #[test]
    fn valid_manifest_passes() {
        assert_eq!(manifest_fixture().validate(), Ok(()));
    }

    #[test]
    fn wrong_write_rule_fails_closed() {
        let mut m = manifest_fixture();
        m.write_rule = "interp_v2".into();
        assert_eq!(
            m.validate(),
            Err(ManifestError::WrongWriteRule {
                got: "interp_v2".into()
            })
        );
    }

    #[test]
    fn unpinned_revision_fails_closed() {
        let mut m = manifest_fixture();
        m.specialist_revision = String::new();
        assert_eq!(
            m.validate(),
            Err(ManifestError::UnpinnedRevision {
                field: "specialist_revision"
            })
        );
    }

    #[test]
    fn alpha_arity_mismatch_fails_closed() {
        let mut m = manifest_fixture();
        m.alpha = vec![0.1, 0.2];
        assert_eq!(
            m.validate(),
            Err(ManifestError::AlphaArity {
                alpha: 2,
                write_layers: 1
            })
        );
    }

    #[test]
    fn entry_map_forward_uses_exact_row_sums() {
        let m = ConnectorEntryMap {
            w: vec![vec![1.0, 1e16, -1e16, 1.0]],
            b: vec![0.5],
        };
        // Exact row sum: 1.0 + 1 + 0.5 = 2.5; naive summation would lose it.
        assert_eq!(m.forward(&[1.0, 1.0, 1.0, 1.0]).unwrap(), vec![2.5]);
    }
}
