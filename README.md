# lip-core

Reference/interchange crate for the Latent Interconnect Protocol (LIP,
"AI Mindmeld") `interp_v1` write rule. SZL Holdings OUROBOROS absorption
study artifact.

## Scope and data boundary

The crate does not load models, run connectors, or train anything. Clinical scope and data acceptance are UNKNOWN; the excerpt does not establish that the crate is non-clinical, not a clinical tool, or not for clinical use, or that it has a no PHI, no patient data, or synthetic-only boundary.

## Provenance and honesty labels

- **observed**: the `interp_v1` write rule semantics and the connector
  library-card fields, read directly from PolymathicAI/AI-Mindmeld at
  upstream commit `9af4696c730a3600ee16181c71089ede8865954b`
  (paper: arXiv 2610.30215).
- **derived**: this crate's bit-exact binary64 reproduction of those
  semantics, matching the SZL reference Python mirror (`lip_interp.py`)
  and its fixture battery (`szl.lip.fixtures/v1`).
- **NOT upstream conformance**: this crate has NOT been verified against
  upstream tests, and does not load models, run connectors, or train
  anything. NOT affiliated with, endorsed by, or verified by
  Polymathic AI.

## What it provides

- `interp::interp(h, delta, alpha)`: the `interp_v1` write rule on `f64`
  slices, with the upstream `EPS = 1e-6` norm clamps. NaN/Inf inputs are
  rejected fail-closed.
- `interp::standardize(e, mu, s)`: EPS-guarded standardization.
- `interp::norm`: Euclidean norm with exact summation.
- `manifest::{ConnectorManifest, ConnectorEntryMap}`: typed connector
  metadata with fail-closed validation (pinned revisions only; no
  mutable `main`; `write_rule` must be `interp_v1`).
- `exact_sum::fsum`: exact (correctly rounded) binary64 summation, a port
  of CPython's `math.fsum`, so norm and forward results match the
  reference mirror bit-for-bit.
- `sha256`, `json`: small std-only support modules so the fixture gate
  has zero dependencies.

## Fixture gate

`tests/interp_v1_fixtures.rs` consumes the reference battery
(`tests/fixtures/interp_v1.json`, schema `szl.lip.fixtures/v1`)
byte-for-byte: a sha256 gate pins the exact file bytes, and every one of
its 15 vectors (nominal, corner, adversarial, and two disclosed
degenerates: `delta = 0` with `alpha = 1` collapsing to 0, and exact
`m = 0` cancellation) must reproduce bit-exactly.

## Doctrine

- std-only, zero dependencies, `#![forbid(unsafe_code)]`; both enforced
  in CI.
- IEEE-754 binary64 with exact summation (satisfies the upstream
  "computed at >= float32" promotion contract).
- Salad-only training authority: this crate does no training and never
  will.

## What this is NOT

- It is not upstream conformance and has not been verified against upstream tests.
- It does not load models, run connectors, or train anything.
- It is not affiliated with, endorsed by, or verified by Polymathic AI.
- It does not accept mutable `main` in connector manifests; revisions must be pinned and `write_rule` must be `interp_v1`.

## License

Apache-2.0. The upstream AI-Mindmeld project is a separate work by
Polymathic AI and is not affiliated with this crate.
