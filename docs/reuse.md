# Rebuild deliberately; reuse pragmatically

RI intends to replace internet software, including tooling, in bounded steps.
Existing software is a baseline to improve upon, not a reason to veto an approved
rewrite. Reuse suitable capabilities during the transition so each replacement
can be built, compared and independently verified before it takes over.

## Distinguish the role

| Role | Rule |
| --- | --- |
| Rewrite target | Build a deliberate replacement within a reviewed scope, with security, performance, compatibility and data-preservation targets. Compare it with existing implementations. |
| Supporting tool | Use existing tools to build, coordinate and independently verify replacements. Record their role and reconsider them when requirements change; temporary use does not remove tooling from the long-term rewrite ambition. |
| Shipped dependency | Evaluate direct and transitive security, maintenance, resource and operational cost. A build-time dependency can also affect shipped artifacts. |
| Protocol or data format | Preserve interoperability and user data unless an explicitly reviewed change justifies a compatibility break and provides a migration strategy. |

These roles can overlap: a library can be a future rewrite target and a current
shipped dependency. Record both in its component spec or reuse assessment. The
[component plan](components.md) records initial direction, not release readiness.

## Evaluate before choosing

Define the required behavior and investigate existing implementations and primary
sources. Start with capabilities already in the stack, supported configuration,
maintained libraries and existing formats. Compare the smallest suitable options
against a bounded replacement under the same acceptance conditions.

Assess requirement fit, interoperability, migration, direct and transitive
packages, enabled features, native/FFI code, privileges and build execution.
Include maintenance, security response, provenance, license compatibility,
resource budgets, additional services/databases, integration, upgrades and the
ability to replace or remove the choice later. Label estimates and unknowns;
do not invent measurements or equate a Rust implementation with suitability.
There is no universal acceptable dependency count.

## Decide within delegated scope

Agents may reuse suitable tools and dependencies, or implement an approved rewrite,
within existing permissions, requirements and recorded decision boundaries. Briefly
record the role, options, sources, choice and important tradeoffs in the PR. Routine
work within those boundaries needs no extra human gate or separate decision paper.
The existence of a comparable implementation alone does not trigger escalation
for an already approved rewrite. Conversely, the mission is not permission to
expand one task into replacing every adjacent tool or dependency at once.

Escalate unclear rewrite scope, suitability or acceptable dependency cost; proposed
changes to security boundaries, data guarantees, licensing obligations or material
operating costs; and unresolved conflicts between requirements. Use the
[decision template](../templates/reuse-decision.md): one question, alternatives,
evidence and unknowns, recommendation, affected requirements and requested human
expertise. Record the human's explicit decision, rationale and scope; silence is
not approval. Pause the dependent choice and implementation while awaiting it.
Continue independent authorized work. A bounded comparison prototype must not
become implicit adoption or deployment.

## Current catalog decision

Use the existing Rust CLI, serde/serde_json and repository files for the component
catalog. Reuse Cargo manifests and `cargo metadata` for Rust package facts rather
than inventing a package manager. See the
[Cargo documentation](https://doc.rust-lang.org/cargo/commands/cargo-metadata.html).

Keep Backstage out for now: no platform, runtime dependency or descriptor-format
adoption. A directory and offline catalog do not currently justify introducing a
developer portal. Reconsider through an explicit human decision if demonstrated
needs change. This choice does not authorize rebuilding Backstage itself.

## Review

Explain material reuse/rebuild choices, including their role, or mark the assessment
not applicable with a reason. Reviewers check evidence and required human decisions
before merge. Structural checks cannot decide suitability or certify security.
