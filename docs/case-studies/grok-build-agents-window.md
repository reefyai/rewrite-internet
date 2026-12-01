# Grok Build Agents Window rewrite

This case study tracks how a team used coding agents to rewrite a product
interface, and what that can teach Rewrite Internet (RI) about coordinating
contributors and verifying releases. Baseline recorded December 1, 2026.

## What the rewrite team reported

- **Scope and people.** Client engineer Paul started a proof of concept with
  agents in late September. He invited teammates when shared Projects became
  available internally. Engineers, product managers, and designers worked in
  one shared Project through planning, building, testing, release, and follow-up.
  Lauren Tan reports roughly six weeks from inception to feature parity. The
  telemetry covers 69 calendar days through the open beta launch.
  [Paul's account](https://x.com/paulr_co/status/2127619306955616689) ·
  [Tan's account](https://x.com/poteto/status/2127474814063645003) ·
  [Launch announcement](https://grok.com/news/cursor-is-now-grok-build)
- **Architecture.** The desktop rewrite reused Dune, Grok Bot's internal
  Electron client framework. Tan describes React code and lint/dependency
  checks that enforce a boundary between Electron's main and renderer code.
  The rewrite moved heavy work to worker threads, removed the window's
  dependence on VS Code internals, and gave desktop and web a shared
  foundation. Grok reports 3× responsiveness, with no published benchmark
  method in the announcement.
  [Dune talk](https://www.youtube.com/watch?v=O_zcc6Xl12g&t=300s) ·
  [Launch announcement](https://grok.com/news/cursor-is-now-grok-build)
- **Repositories and languages.** The public Rust repository covers the
  CLI/TUI and its agent runtime. Its README describes a sync from the internal
  SpaceXAI monorepo and records the source revision. The desktop rewrite's
  repositories, hosting, exact language mix, model mix, cost, review coverage,
  and individual assignments are still open questions.
  [Public Grok Build repository](https://github.com/xai-org/grok-build)

The [team's telemetry post](https://x.com/paulr_co/status/2127618643630706848)
describes one Project from September 23 to November 30, 2026 (Pacific time,
with November 30 partial). These are self-reported counts.

| Measure | Reported value | Interpretation |
| --- | ---: | --- |
| Human collaborators | 28 | People in the Project, with hours and activity distribution unpublished |
| Agent spawns | 21,971 | Cumulative, including 9,795 subagents and side chats |
| Agents active on the busiest day | 1,010 | Daily count, with peak simultaneous activity unpublished |
| Agent turns / human messages | 233,205 / 9,471 | 24.6 turns per message, a measure of activity |
| PRs opened / recorded merges | 8,851 / at least 3,504 | About 128 opens and 51 recorded merges per calendar day. Outcomes of the remaining PRs are unknown. |
| Tool calls | 5,560,981 | About 81,000 per calendar day. Cost per call and total compute are unknown. |
| Quietest hour-of-day bucket | 5,304 turns at 5 a.m. | Sum across the period, about 77 turns per day in that hour on average. The chart pools days. |

## Workflow evidence from related sources

- **Documented Grok Build capabilities.** Each teammate has their own
  coordinator and workers. Teammates share a task board and persistent context.
  One Project can delegate across repositories. The published example workflow
  includes one worker per PR or workstream, separate VMs, independent recording
  for UI evidence, and a combined integration pass. The rewrite team's own
  task board and rules have not been published.
  [Projects docs](https://docs.grok.com/build/agents-window/agent/projects) ·
  [Example project workflow](https://docs.grok.com/build/agents-window/help/ai-features/projects)
- **Adjacent Grok Bot practice.** Tan describes a human initiating a release
  cut, a bot asking contributors for blockers, and agents testing the running
  build. CI selects checks by changed directories, and the team uses unit,
  integration, and selected end-to-end tests. The public pstack guide shows
  how to define finish conditions and capture evidence from a running artifact.
  Apply this evidence to Grok Bot. Its use in the Agents Window rewrite remains
  unconfirmed.
  [Release and QA](https://x.com/poteto/status/2107527180263829827) ·
  [CI scope](https://x.com/poteto/status/2107601625804378182) ·
  [Test coverage](https://x.com/poteto/status/2107516481844269509) ·
  [pstack verification guide](https://github.com/cursor/plugins/blob/main/pstack/docs/guide/06-verify-and-ship.md)

## What this suggests for RI

These are proposals to test against RI's own results. Practice changes belong
in the relevant [phase-one plan](../phase-1.md) or
[review guidance](../review.md), with the evidence linked from this case study.

- **Share coordination across repos.** Scope the pilot to one release goal.
  Put versioned requirements, decisions, and claimable tasks in the central
  project. Link each task to its component repo and acceptance checks. Measure
  time to a first useful contribution and time waiting for review.
- **Turn recurring review findings into runnable checks.** Give contributors a
  reference implementation or a known-good example, and use typed interfaces
  and CI to enforce agreed boundaries. For a signed update, a verifier can boot
  the exact artifact in QEMU, check live activation and data across a reboot,
  and record the results. A separate builder checks reproducibility. Experts
  guide requirements and review evidence on security, compatibility, and data
  guarantees.
- **Measure verified output.** Count verified changes shipped per maintainer
  hour. Track accepted findings separately and credit verified bugs alongside
  features. Record verification time, queue age, and integration failures so
  changes to the process can be evaluated.

## Intake model

A scenario for sizing the review queue. The Grok baseline is
`8,851 opened PRs ÷ 28 collaborators ÷ 69 calendar days × 7 ≈ 32.1 PRs per
collaborator per week`. “Active RI contributors” below assumes the same
average activity as the reported cohort. The model assumes linear scaling
and five minutes of human triage per incoming PR. It estimates intake only.
RI contribution sizes, available time, validation, and release rates need
their own measurements.

| Active RI contributors | Incoming PRs/week | Human triage hours/week |
| ---: | ---: | ---: |
| 10 | ~321 | ~27 |
| 100 | ~3,207 | ~267 |
| 1,000 | ~32,069 | ~2,672 |

Separately, five maintainers with two review hours each per week and 15
minutes per review can start about 40 reviews per week. With 10 contributors
at the modeled intake, roughly one in eight submissions could enter that
review queue without it growing. Use actual RI intake, time spent in each
stage, and the share ready for review to replace these assumptions when
pilot data is available.

## Add evidence and revise the model

Add a row when a source clarifies a metric, a participant describes a
workflow, or RI produces comparable measurements. Record the date, project
and scope, the value with its unit, denominator and window where applicable,
the original source or artifact, and what it changes. Label evidence as
team-reported, documented capability, RI measurement, or assumption. Note
independent reproduction when it exists. Keep the prior assumptions visible
when materially changing the forecast and link the PR for any practice change.

| Recorded | Scope and evidence | Source or artifact | Effect on RI |
| --- | --- | --- | --- |
| 2026-12-01 | Agents Window, team-reported intake over 69 calendar days | [Original charts](https://x.com/paulr_co/status/2127618643630706848) | Initial external reference for intake. Replace with RI observations when available. |
| 2026-12-01 | Agents Window, participant account of prototype, team expansion, and roughly six weeks to parity | [Paul](https://x.com/paulr_co/status/2127619306955616689) · [Tan](https://x.com/poteto/status/2127474814063645003) | Compare a pilot with a scoped parity target. Track prototype, parity, and verified release as distinct milestones. |
