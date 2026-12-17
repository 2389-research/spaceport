# Implementation task graph

**Generated from `plan/tasks.json`; this is not a second progress tracker.**

## T00 — Pin, inventory and reproduce the baseline

Status: **done** · Prerequisites: none

Pin source/toolchain; generate actual feature/dependency/capability evidence and isolated baseline. No broad code deletion.

Requirements: SP-001, SP-004, SP-024, SP-025, SP-026

Acceptance: A01, A45, A47

Gates to investigate: G-CHAT, G-PORT, G-FILE, G-OBS, G-PLATFORM

Gates this task must close: none; record findings without claiming full parity

## T01 — Isolate Spaceport development identity

Status: **blocked** · Prerequisites: T00

Separate names/state/control endpoint from upstream; preserve compatibility and attribution. Production values remain gated.

Requirements: SP-001, SP-022, SP-025

Acceptance: A42, A47

Gates to investigate: G-RELEASE

Gates this task must close: none; record findings without claiming full parity

## T02 — Adapt the verified Core capability boundary

Status: **in_progress** · Prerequisites: T00

Typed Core calls/streams/capabilities with explicit runtime targets and no new remote manager; existing Herdr 1 routes remain allowed under D58.

Requirements: SP-003, SP-004, SP-005, SP-006, SP-019, SP-020

Acceptance: A02, A03, A04, A05, A53

Gates to investigate: G-MACHINE

Gates this task must close: none; record findings without claiming full parity

## T03 — Build one authoritative view projection

Status: **in_progress** · Prerequisites: T02

Keep each view authoritative for its selected runtime; retain Herdr 1 snapshots and implement namespaced Core presentation documents and local view preferences. Core-only default startup is no longer required under D58.

Requirements: SP-002, SP-007, SP-013, SP-018, SP-024

Acceptance: A06, A07, A08, A09, A24, A53

Gates to investigate: none additional

Gates this task must close: none; record findings without claiming full parity

## T04 — Remove excluded product feature families

Status: **blocked** · Prerequisites: T01, T03

Delete IDE/Git/GitHub/browser/cloud/Teleport/orchestration/mod/scheduler surfaces and dependencies in coherent units.

Requirements: SP-002, SP-015, SP-016, SP-022

Acceptance: A28, A29, A30, A33, A34

Gates to investigate: G-LINK

Gates this task must close: G-LINK

## T05 — Prove terminal and lifecycle parity

Status: **in_progress** · Prerequisites: T03

Prove supported local/remote Herdr 1 and Core terminal attach, input, window lifecycle and process survival through the retained renderer; record runtime-specific coverage.

Requirements: SP-002, SP-008, SP-012, SP-013, SP-018, SP-020

Acceptance: A09, A10, A11, A12, A13, A22, A23, A24, A40

Gates to investigate: none additional

Gates this task must close: none; record findings without claiming full parity

## T06 — Preserve native chat under the ownership contract

Status: **in_progress** · Prerequisites: T03, T05

Keep renderer/host adapter where valid; remove desktop-owned conversion/resume/config; prove route or record blocked parity.

Requirements: SP-003, SP-009, SP-010, SP-019, SP-026

Acceptance: A14, A15, A16, A17, A54, A55

Gates to investigate: G-CHAT

Gates this task must close: none; record findings without claiming full parity

## T07 — Adapt hosts, transfers and service access

Status: **in_progress** · Prerequisites: T02, T03

Preserve host/file/service UX through separately verified Herdr 1 or Core routes; no public rebinding or new transport workaround. Core-specific gaps remain until verified or explicitly rescoped with evidence.

Requirements: SP-006, SP-014, SP-019, SP-026

Acceptance: A04, A05, A25, A26, A27, A28

Gates to investigate: G-PORT, G-FILE, G-MACHINE

Gates this task must close: none; record findings without claiming full parity

## T08 — Preserve activity and attention without collectors

Status: **blocked** · Prerequisites: T03, T06

Existing timeline and notifications consume authoritative data; usage/job gaps explicit; no background service.

Requirements: SP-002, SP-010, SP-011, SP-012, SP-013, SP-021

Acceptance: A18, A19, A20, A21, A24, A41

Gates to investigate: G-OBS

Gates this task must close: G-OBS

## T09 — Unify client commands and structured inspection

Status: **in_progress** · Prerequisites: T03, T05

One catalog for existing GUI/CLI; exact targets, bounded observations, honest outcomes and preserved confirmations.

Requirements: SP-017, SP-018, SP-019, SP-020, SP-021, SP-024

Acceptance: A16, A17, A35, A36, A37, A38, A39, A41, A45, A46, A52, A55

Gates to investigate: none additional

Gates this task must close: none; record findings without claiming full parity

## T10 — Delete mobile and excluded remnants and finalize dependencies

Status: **in_progress** · Prerequisites: T04, T05, T06, T07, T08, T09

Remove all excluded reachable behavior and packaged services after necessary pure primitives are extracted.

Requirements: SP-004, SP-015, SP-016, SP-017, SP-022, SP-026

Acceptance: A29, A30, A31, A32, A42, A54

Gates to investigate: none additional

Gates this task must close: none; record findings without claiming full parity

## T11 — Run native desktop and end-to-end qualification

Status: **in_progress** · Prerequisites: T10

Native platform, adversarial, resource and agent-usability evidence. Unproved requirements remain blocked.

Requirements: SP-001, SP-002, SP-008, SP-012, SP-018, SP-019, SP-020, SP-024, SP-026

Acceptance: A33, A34, A38, A39, A40, A46, A48, A49, A50, A51, A52

Gates to investigate: G-CHAT, G-PORT, G-FILE, G-OBS, G-PLATFORM

Gates this task must close: G-OBS, G-PLATFORM

## T12 — Complete release identity and verified updates

Status: **blocked** · Prerequisites: T01, T10, T11

Owner-controlled signed packages and verified platform/package update routes after D60 removes the inherited custom updater; no publishing without authorization; all product gates reconciled.

Requirements: SP-022, SP-023, SP-025, SP-026

Acceptance: A42, A43, A44, A48, A49, A50, A51

Gates to investigate: G-RELEASE, G-PLATFORM

Gates this task must close: G-RELEASE, G-PLATFORM

## T13 — Optional private mobile push publication

Status: **blocked** · Prerequisites: T01

Optional outbound-only encrypted push publication from running GPUI per D76/SP-027: publisher seam crate, QR pairing and encrypted envelopes, minimal relay, generic-fallback alerts; remote widgets and Live Activities only behind their spike gates. Record G-PUSH-ACTIVITY evidence before any non-generic Live Activity claim.

Requirements: SP-027, SP-017

Acceptance: A56, A57, A58, A59

Gates to investigate: G-PUSH-TRANSPORT, G-PUSH-CRYPTO, G-PUSH-ACTIVITY

Gates this task must close: G-PUSH-TRANSPORT, G-PUSH-CRYPTO

## R0 — Verify Rex control, identity and terminal contracts

Status: **blocked** · Prerequisites: none

[#547](https://github.com/2389-research/spaceport/issues/547) Pin a build and collect sanitized schemas in an isolated fixture. Check native control, authentication, the terminal codec and distribution terms. Record separate decisions for monitoring and interaction.

Requirements: SP-028, SP-005, SP-004, SP-006

Acceptance: RX01, RX02, RX03, RX26

Gates to investigate: G-REX-OBSERVE, G-REX-DATA, G-REX-TERMS, G-REX-MOBILE

Gates this task must close: none; record findings without claiming full parity

## RA — Own every Rex device in one shared runtime

Status: **not_started** · Prerequisites: R0

Contract: `docs/11-rex-runtime-interfaces.md`. [#1046](https://github.com/2389-research/spaceport/issues/1046) Move each device's verified connection, subscriptions, current state, terminal workers and operation records out of GPUI into `spaceport-rex-runtime`, so the window renders snapshots and submits explicit actions while `spaceport rex` inspects the same state. Every event carries its device and connection generation, and recovery stops on user disconnect, changed trust and unknown writes. [#1047](https://github.com/2389-research/spaceport/issues/1047) then recovers eligible devices without GPUI.

Requirements: SP-028, SP-004, SP-018, SP-020

Acceptance: RX01, RX02, RX04, RX05, RX06, RX16

Gates to investigate: G-REX-OBSERVE, G-REX-DATA

Gates this task must close: none; record findings without claiming full parity

## R1 — Observe Rex sessions and agent status in Rust

Status: **blocked** · Prerequisites: R0

[#548](https://github.com/2389-research/spaceport/issues/548) Require a verified observation contract. Bound the snapshot handoff and event queue. Test exact identities, replacement records, removals and loss of transport against a disposable server. Keep input disabled.

Requirements: SP-028, SP-018, SP-013, SP-020, SP-011

Acceptance: RX04, RX05, RX06, RX07

Gates to investigate: G-REX-OBSERVE, G-REX-TERMS

Gates this task must close: G-REX-OBSERVE, G-REX-TERMS

## R2 — Show the Rex roster in the desktop sidebar and CLI

Status: **blocked** · Prerequisites: R1

[#549](https://github.com/2389-research/spaceport/issues/549) Add explicit opt-in, agent search, freshness, capability refusals and structured inspection. Verify passive observation beside an official client. Keep live previews behind the terminal gate.

Requirements: SP-028, SP-011, SP-017

Acceptance: RX08, RX27

Gates to investigate: G-REX-OBSERVE, G-REX-TERMS

Gates this task must close: G-REX-OBSERVE, G-REX-TERMS

## R3 — Attach one native desktop terminal to Rex

Status: **blocked** · Prerequisites: R0, R2

[#550](https://github.com/2389-research/spaceport/issues/550) Require the R0 terminal contract. Verify first paint, history, input, resize and ownership changes. Reject stale targets and tickets. Measure flood behavior and prove that detach leaves work running.

Requirements: SP-028, SP-008, SP-018, SP-019, SP-012, SP-013, SP-003, SP-020

Acceptance: RX09, RX10, RX11, RX13, RX14, RX15, RX16, RX17, RX20

Gates to investigate: G-REX-OBSERVE, G-REX-DATA, G-REX-TERMS

Gates this task must close: G-REX-OBSERVE, G-REX-DATA, G-REX-TERMS

## R4 — Map Rex layout and session actions to Spaceport

Status: **not_started** · Prerequisites: R3

[#551](https://github.com/2389-research/spaceport/issues/551) Reconcile external layout changes. Keep local view actions separate from confirmed server mutations. Report uncertain and partial outcomes in the UI and CLI. Keep running work discoverable.

Requirements: SP-028, SP-018, SP-007

Acceptance: RX12, RX18, RX19

Gates to investigate: G-REX-DATA

Gates this task must close: G-REX-DATA

## R5 — Qualify Rex on iOS and Android

Status: **not_started** · Prerequisites: R3

[#552](https://github.com/2389-research/spaceport/issues/552) Share identity and observation logic. Prove native rendering, trust, draft targeting and recovery on each platform. Test upgrades and rollback with mixed hosts. Require R4 for lifecycle actions.

Requirements: SP-028, SP-001, SP-013, SP-025

Acceptance: RX21, RX22, RX23

Gates to investigate: G-REX-DATA, G-REX-MOBILE

Gates this task must close: G-REX-DATA, G-REX-MOBILE

## R6 — Qualify Rex files, attachments and local services

Status: **not_started** · Prerequisites: R3

[#553](https://github.com/2389-research/spaceport/issues/553) Verify each action separately. Test hostile paths, interrupted transfers, cleanup and target changes. Refuse unsupported services and chat without fallback. Require R5 for mobile claims.

Requirements: SP-028, SP-014, SP-010

Acceptance: RX24, RX25

Gates to investigate: G-REX-DATA, G-REX-SERVICES

Gates this task must close: G-REX-DATA, G-REX-SERVICES

## R7 — Qualify opt-in Rex rollout and rollback

Status: **not_started** · Prerequisites: R4, R5, R6

[#554](https://github.com/2389-research/spaceport/issues/554) Verify the claimed platforms and independent Herdr regressions. Record resource measurements, redacted diagnostics, rollback and two weeks of optional dogfood results. Keep runtime defaults unchanged.

Requirements: SP-028, SP-025, SP-005, SP-012, SP-020, SP-017

Acceptance: RX28, RX01, RX15, RX20, RX27

Gates to investigate: G-REX-OBSERVE, G-REX-DATA, G-REX-TERMS, G-REX-MOBILE, G-REX-SERVICES, G-REX-RELEASE

Gates this task must close: G-REX-OBSERVE, G-REX-DATA, G-REX-TERMS, G-REX-MOBILE, G-REX-SERVICES, G-REX-RELEASE
