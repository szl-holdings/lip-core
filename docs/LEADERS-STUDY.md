# LEADERS-STUDY: lip-core (tranche t9, 2026-12-06)

Status: PROPOSE-ONLY research card. This file is a study proposal, not an approved plan and not an implementation. Nothing here authorizes any change to this repository. Merge or close is an owner decision. Scope: public-surface study (GitHub + published standards). Detection rule: every technique carries a source + an applicability test. Unverifiable claims are marked unverified and are not adopted; watch items are listed as watch items with the applicability test showing why they are not adopted.

## Repository under study (measured 2026-12-06)

lip-core: reference/interchange crate for the Latent Interconnect Protocol (LIP, AI Mindmeld) interp_v1 write rule; an SZL OUROBOROS absorption study artifact. Self-labels (verbatim, requester-supplied from the README): observed = interp_v1 semantics + connector library-card fields read from PolymathicAI/AI-Mindmeld at upstream commit 9af4696c730a3600ee16181c71089ede8865954b (paper arXiv 2610.30215); derived = this crate's bit-exact binary64 reproduction matching the SZL reference mirror + fixture battery szl.lip.fixtures/v1; NOT upstream conformance (not verified against upstream tests, not affiliated/endorsed by Polymathic AI); std-only, zero dependencies, #![forbid(unsafe_code)]; sha256 fixture gate pins exact bytes, 15 vectors reproduce bit-exactly; Salad-only training authority: no training ever. No docs/ existed at qualification time (fresh raw root listing 2026-12-06); no study of any name existed; 0 open PRs.

## Domain leaders (versioned interchange protocols / numerical reproducibility)

L1. MCP (Model Context Protocol, Linux Foundation agent-tool standard). Source: AWS Prescriptive Guidance, https://docs.aws.amazon.com/prescriptive-guidance/latest/mcp-strategies/introduction.html (estate round-3 pack L4). Absorb candidate: versioned capability-negotiation semantics for connector manifests (pinned revisions only, fail-closed). Test: an unknown capability version fails closed, never negotiated silently.
L2. Language Server Protocol initialize/version handshake (OUTSIDE-PACK SOURCE, flagged per ruling: this is a public standard not in the estate round-2/3 packs). Source: https://microsoft.github.io/language-server-protocol/ . Absorb candidate: an initialize handshake so an interp writer and reader prove schema agreement (write_rule version) before any tensor write. Test: mismatched write_rule versions abort fail-closed before any mutation.
L3. DSSE PAE byte-stability. Source: https://github.com/secure-systems-lab/dsse/blob/master/protocol.md (estate round-2 pack). Absorb candidate: frozen canonical byte vectors for the connector manifest + fixture gate so any future signing lands on stable bytes. Test: byte-identical re-serialization of every manifest.
W1. (watch only, applicability test unrunnable) Upstream AI-Mindmeld conformance verification: the crate self-labels NOT upstream conformance; running upstream tests is an external-contact, owner-gated action and cannot be tested from this study surface, so it stays a watch item, not adopted.

## UNAPPROVED absorb candidates (none approved by this card)

A1. Capability-negotiation sketch for ConnectorManifest. A2. Initialize-handshake semantics for interp_v1 version agreement. A3. Canonical byte-vector freeze for manifest + fixture gate. A4. (watch) Upstream conformance path, owner-gated.

## Honest gaps

Upstream conformance is explicitly NOT established (crate self-label); upstream evolution past commit 9af4696 is unobserved by this study. The 15-vector fixture battery proves bit-exactness against the SZL mirror, not against upstream. Energy/carbon: UNAVAILABLE (not measured). This study is UNSIGNED and is not an authorization artifact, not Khipu, not a merge approval. Observations are same-day and can drift; re-verify before any use.

## Doctrine preserves

Fail-closed stays the default. MEASURED-only claims. NO_RANKING. Bit-exactness is a correctness property, never a performance claim. Research pilot only; this card creates no obligation and no deadline.
