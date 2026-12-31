//! Show one verified SSH target a local caller proposed in the Add Device
//! form, and let the person accept or cancel it there.
//!
//! The person's decision is the only thing that saves the device: the form
//! submits through the existing Add Device path, which verifies both channels
//! again and applies the host-key policy, and closing the form cancels the
//! proposal with the catalog unchanged. One proposal belongs to the window
//! whose form holds it, and a second window is told the window is busy.

use super::super::{Runtime, Step, set_placeholder};
use super::Devices;
use crate::SpaceportWindow;
use crate::menu::Page;
use crate::rex::hosts::Host;
use gpui::{prelude::*, *};
use spaceport_control_protocol::protocol::rex::Failure;

/// What the person did with a proposal, and the record their answer left.
#[derive(Clone)]
pub(crate) enum Answer {
    Cancelled,
    /// The saved record the accepted add left, with the label it was saved
    /// under and the identity it verified.
    Enrolled(Host),
}

/// One verified SSH target a local caller proposed, and the identity it was
/// expected to answer with. Kept while its dialog is open and until the
/// request that proposed it reads the person's answer.
pub(crate) struct Proposal {
    pub(crate) account: String,
    pub(crate) host_id: String,
    pub(crate) label: String,
    /// What became of the proposal once the person answered, or None while
    /// the dialog holds the question.
    pub(crate) outcome: Option<Answer>,
    /// The window whose Add Device form holds this question.
    pub(crate) owner: WindowId,
    /// The round this question was put in. Each new proposal takes the next
    /// one, so a request bound to a round never reads another's answer.
    pub(crate) round: u64,
    pub(crate) target: String,
}

/// What the background check of one proposed SSH alias found.
pub(crate) enum Checked {
    /// The catalog already holds this target under this label and identity,
    /// so nothing was touched, and a disabled or disconnected device stays so.
    AlreadyVerified(Host),
    /// The target or label is taken, or the address did not answer as the
    /// identity the caller expected.
    Conflict(String),
    /// The address could not be verified now, or the catalog could not be
    /// read.
    Unavailable(String),
    /// The address verified as the expected identity and is not saved yet.
    Verified(Host),
}

impl Devices {
    /// Whether the open Add Device dialog is already the confirmation for
    /// this proposed target and identity in this window, so a repeated
    /// request focuses it again instead of opening a second dialog.
    pub(crate) fn proposal_is_open(
        cx: &App,
        owner: WindowId,
        target: &str,
        label: &str,
        account: &str,
        host_id: &str,
    ) -> bool {
        cx.try_global::<Self>().is_some_and(|devices| {
            devices.proposal.as_ref().is_some_and(|proposal| {
                proposal.owner == owner
                    && proposal.outcome.is_none()
                    && proposal.target == target
                    && proposal.label == label
                    && proposal.account == account
                    && proposal.host_id == host_id
            })
        })
    }

    /// The window holding an unanswered proposal, when one is open now.
    pub(crate) fn open_proposal_owner(cx: &App) -> Option<WindowId> {
        cx.try_global::<Self>()
            .and_then(|devices| devices.proposal.as_ref())
            .filter(|proposal| proposal.outcome.is_none())
            .map(|proposal| proposal.owner)
    }

    /// What the person has done with the proposal for `target` in `owner`,
    /// once the dialog has their answer. A request that joined the open
    /// dialog reads the same answer as the one that opened it; a request bound
    /// to another round reads nothing, because the record is another question.
    pub(crate) fn proposal_answer(
        cx: &App,
        owner: WindowId,
        target: &str,
        round: u64,
    ) -> Option<Answer> {
        let proposal = cx.try_global::<Self>()?.proposal.as_ref()?;
        (proposal.owner == owner && proposal.target == target && proposal.round == round)
            .then(|| proposal.outcome.clone())
            .flatten()
    }

    /// The answer a sibling request already gave for this exact proposal, so
    /// a slower identical request answers from it instead of reopening the
    /// dialog the person already answered.
    pub(crate) fn matching_answer(
        cx: &App,
        owner: WindowId,
        target: &str,
        label: &str,
        account: &str,
        host_id: &str,
    ) -> Option<Answer> {
        let proposal = cx.try_global::<Self>()?.proposal.as_ref()?;
        (proposal.owner == owner
            && proposal.target == target
            && proposal.label == label
            && proposal.account == account
            && proposal.host_id == host_id)
            .then(|| proposal.outcome.clone())
            .flatten()
    }

    /// What a sibling request for the same target settled under any label.
    /// A target a sibling just enrolled must never be opened again.
    pub(crate) fn answered_target(cx: &App, owner: WindowId, target: &str) -> Option<Answer> {
        let proposal = cx.try_global::<Self>()?.proposal.as_ref()?;
        (proposal.owner == owner && proposal.target == target)
            .then(|| proposal.outcome.clone())
            .flatten()
    }

    /// The round the app's proposal record is on: a request captures it when
    /// it starts, so a record settled before that is not taken for a sibling's
    /// answer.
    pub(crate) fn proposal_round(cx: &App) -> u64 {
        cx.try_global::<Self>()
            .map_or(0, |devices| devices.proposal_rounds)
    }

    /// Whether a Core add still waiting for its outcome holds Add Device, so a
    /// proposal cannot be shown there now.
    pub(crate) fn proposal_blocked(cx: &App) -> bool {
        cx.try_global::<super::super::core::Gate>()
            .is_some_and(|gate| !matches!(gate.state(), super::super::core::State::Idle))
    }

    /// Whether this window still holds the proposal for `target` in `round`,
    /// answered or open: a request bound to that round reads this to tell the
    /// question it joined from one that ended or was replaced.
    pub(crate) fn proposal_held(cx: &App, owner: WindowId, target: &str, round: u64) -> bool {
        cx.try_global::<Self>()
            .and_then(|devices| devices.proposal.as_ref())
            .is_some_and(|proposal| {
                proposal.owner == owner && proposal.target == target && proposal.round == round
            })
    }

    /// Records the saved record an add finished with as the proposal's
    /// answer, only when it is this window's open proposal for that target
    /// and the record still answers as the identity the proposal verified.
    /// A changed identity is never enrolled.
    pub(super) fn settle_saved(&mut self, owner: WindowId, target: &str) {
        let Some(host) = self
            .hosts
            .iter()
            .find(|host| host.target == target)
            .cloned()
        else {
            return;
        };
        let Some(proposal) = &mut self.proposal else {
            return;
        };
        if proposal.owner != owner
            || proposal.target != target
            || proposal.outcome.is_some()
            || proposal.account != host.account()
            || proposal.host_id != host.host_id()
        {
            return;
        }
        proposal.outcome = Some(Answer::Enrolled(host));
    }

    /// Records that the person closed the open proposal unanswered.
    pub(super) fn cancel_open_proposal(&mut self, owner: WindowId, target: Option<&str>) {
        if let Some(proposal) = &mut self.proposal
            && proposal.owner == owner
            && proposal.outcome.is_none()
            && target.is_none_or(|target| proposal.target == target)
        {
            proposal.outcome = Some(Answer::Cancelled);
        }
    }

    /// Records a cancel for a window that is gone, so its waiting request
    /// answers at once instead of leaving a stale open proposal behind.
    pub(crate) fn cancel_proposal_for(cx: &mut App, owner: WindowId, target: &str) {
        if cx.try_global::<Self>().is_none() {
            return;
        }
        cx.global_mut::<Self>()
            .cancel_open_proposal(owner, Some(target));
    }

    /// Records a cancel for a window that closed with its question unanswered,
    /// whichever destination it held, so a dead owner does not keep the other
    /// windows from proposing a device.
    pub(crate) fn cancel_dead_owner(cx: &mut App, owner: WindowId) {
        if cx.try_global::<Self>().is_none() {
            return;
        }
        cx.global_mut::<Self>().cancel_open_proposal(owner, None);
    }
}

/// The identity the open proposal for this add expects the address to answer
/// with, or None for a device the person typed themselves. The label is the
/// person's to edit; the destination and identity are the proposal's.
pub(super) fn expectation(cx: &App, owner: WindowId, target: &str) -> Option<(String, String)> {
    cx.try_global::<Devices>()
        .and_then(|devices| devices.proposal.as_ref())
        .filter(|proposal| {
            proposal.owner == owner && proposal.outcome.is_none() && proposal.target == target
        })
        .map(|proposal| (proposal.account.clone(), proposal.host_id.clone()))
}

/// Whether a verified connection answers as the proposal expected, or as
/// whatever the person typed. A changed identity is never saved under the
/// proposal's answer.
pub(super) fn matches(expected: &Option<(String, String)>, host: &Host) -> bool {
    expected
        .as_ref()
        .is_none_or(|(account, host_id)| host.account() == account && host.host_id() == host_id)
}

/// The verified connection a proposal add made, or why it cannot be saved:
/// the identity that answered must still be the one the proposal verified.
pub(super) fn enrollable(
    expected: &Option<(String, String)>,
    host: &Host,
) -> Result<(), super::Refusal> {
    if matches(expected, host) {
        return Ok(());
    }
    Err(super::Refusal::new(
        Failure::ChangedIdentity,
        crate::i18n::fl!("add-device-rex-proposal-changed"),
    ))
}

/// What a proposed device's accept must still hold before it is saved: the
/// request that asked for it is live, and the identity that answered is still
/// the one the proposal verified, so a changed server is refused before
/// anything is written. Returns the handle that keeps the request live while
/// the save runs.
pub(super) fn approved(
    request: &std::sync::Weak<()>,
    expected: &Option<(String, String)>,
    host: &Host,
) -> Result<std::sync::Arc<()>, super::Refusal> {
    enrollable(expected, host)?;
    request.upgrade().ok_or_else(|| {
        super::Refusal::new(
            Failure::Unreachable,
            crate::i18n::fl!("add-device-rex-failed"),
        )
    })
}

/// Test seam: puts a Core add in flight, so a proposal that arrives now finds
/// Add Device held.
#[cfg(test)]
impl Devices {
    pub(crate) fn hold_for_core_add(cx: &mut App) {
        use super::super::core::{Gate, Request};
        Gate::install(cx);
        let Some(request) = Request::new("core@host", "", "") else {
            return;
        };
        let _ = cx.global::<Gate>().begin(request);
    }
}

impl SpaceportWindow {
    /// Show the Add Device form for a verified SSH target a local caller
    /// proposed. The verified address and label are filled in for the person
    /// to accept or cancel; a second request for the same target keeps this
    /// one dialog and focuses its address field again. Returns whether the
    /// window shows this proposal now.
    pub(crate) fn propose_rex_device(
        &mut self,
        target: &str,
        label: &str,
        account: &str,
        host_id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.rex_enabled || self.device_setup_unavailable().is_some() {
            return false;
        }
        if cx.try_global::<Devices>().is_none() {
            return false;
        }
        let owner = self.window_id;
        // An open proposal belongs to the window asking for it: another
        // window's question cannot be replaced from here.
        if Devices::open_proposal_owner(cx).is_some_and(|other| other != owner) {
            return false;
        }
        // A form waiting for a Core add to settle is not a page a proposal may
        // replace: the pending Core add would be hidden behind it.
        if Devices::proposal_blocked(cx) {
            return false;
        }
        if self.menu.page.is_some() {
            if self.menu.page != Some(Page::AddDevice)
                || !Devices::proposal_is_open(cx, owner, target, label, account, host_id)
            {
                return false;
            }
            if let Some(form) = &self.menu.device_setup {
                window.focus(&form.fields[0].read(cx).focus.clone(), cx);
            }
            cx.notify();
            return true;
        }
        self.open_add_device(window, cx);
        let Some(form) = &mut self.menu.device_setup else {
            return false;
        };
        // The proposal is an SSH Rex destination whoever the caller's default
        // runtime is, and its form is ready to submit.
        form.runtime = Runtime::Rex;
        form.step = Step::Form;
        form.error = None;
        for (index, field) in form.fields.iter().take(2).enumerate() {
            field.update(cx, |input, cx| {
                set_placeholder(input, index, Runtime::Rex, cx)
            });
        }
        form.fields[0].update(cx, |input, cx| input.set_text_at(target, target.len(), cx));
        form.fields[1].update(cx, |input, cx| input.set_text_at(label, label.len(), cx));
        let focus = form.fields[0].read(cx).focus.clone();
        {
            let devices = cx.global_mut::<Devices>();
            devices.proposal_rounds += 1;
            devices.proposal = Some(Proposal {
                account: account.to_owned(),
                host_id: host_id.to_owned(),
                label: label.to_owned(),
                outcome: None,
                owner,
                round: devices.proposal_rounds,
                target: target.to_owned(),
            });
        }
        window.focus(&focus, cx);
        cx.notify();
        true
    }

    /// Closing the Add Device dialog unanswered cancels the proposal it
    /// showed: the person did not accept it, so the catalog stays as it was.
    pub(crate) fn cancel_proposal(&mut self, cx: &mut Context<Self>) {
        if self.menu.page != Some(Page::AddDevice) {
            return;
        }
        let owner = self.window_id;
        let open = cx.try_global::<Devices>().is_some_and(|devices| {
            devices
                .proposal
                .as_ref()
                .is_some_and(|proposal| proposal.owner == owner && proposal.outcome.is_none())
        });
        if open {
            cx.global_mut::<Devices>().cancel_open_proposal(owner, None);
        }
    }
}
