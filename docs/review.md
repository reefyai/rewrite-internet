# Review and evidence boundaries

Humans and agents define requirements together. Experts provide intent, domain
constraints, representative examples and non-goals. Reusable decisions let
agents proceed without repeating the same questions.

Escalate conflicting standards, ambiguous intent, changed trust boundaries,
compatibility or data guarantees, changed acceptance criteria and high-impact
operational decisions. Use the decision template: one question, sources,
alternatives, recommendation, impacted requirements and requested decision.
Silence does not approve a consequential change.

Follow [the rebuild and reuse policy](reuse.md): distinguish approved rewrite
targets, supporting tools and shipped dependencies. Agents record routine choices
within delegated scope; unclear scope or dependency tradeoffs require an explicit
human decision before dependent implementation proceeds. Existing software does
not veto an already approved rewrite.

Routine formatting and structural validation are automated. Maintainers review
merges and can delegate bounded areas to qualified reviewers as participation
grows. Initially repository ownership is not proof of domain expertise. Track
the domain reviewer and the question they decided instead of claiming a universal
expert approval. Builder and verifier roles should be separate; a different model
name alone does not make evidence independent.

Evidence states are explicit: proposed, measured, independently reproduced,
reviewed, or formally proved for a named property. They are not interchangeable.
Specs and evidence reference exact revisions. Performance targets include workload,
hardware, resource limits and methodology; never infer performance from language.

The acceptance gate reads candidate documents using the Rust validator compiled
from the base commit, with schemas embedded from that revision. A separate
read-only, disposable CI job builds and tests candidate Rust tooling without
production secrets; those tests are not the protected acceptance contract.
The initial migration PR has an explicit legacy-base bootstrap path because
its base has no Rust crate. That one transition needs maintainer review; once
main contains Cargo.toml, the base-commit Rust gate is used.
Validator, schema, workflow and acceptance changes require review. Their own
candidate test execution is a separate maintainer action in an isolated runner.
There is no automatic merge or release. No production credentials are needed.

The bootstrap gate validates structure, local links and traceability, not truth
of a benchmark or absence of vulnerabilities. Phase one must define independent
unit/property, integration, conformance, fuzzing, static analysis and appropriate
formal checks. QEMU and finite real-hardware gates apply where behavior needs
them; no simulation stands for a completed hardware check.

Code and data version separately. Stateful specs need migrations across skipped
versions, interruption recovery, backup/restore and explicit downgrade behavior.
Returning stale devices require remediation isolation before normal operation.
