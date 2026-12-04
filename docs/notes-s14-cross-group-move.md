# Moving a pane between core groups — S14 design note, 2026-12-04

This is the design note backlog row **S14** asked for before slice L5 of the Herdr 2 lifecycle
cluster was scheduled: move a pane across core groups (upstream **#1243**, our **#369 step 4**),
the last of the eighteen items in [#364](https://github.com/2389-research/spaceport/issues/364).
It is the fifth slice of [`notes-chat-lifecycle-design.md`](notes-chat-lifecycle-design.md) §5.5;
that note named the wall, this one says exactly how it comes down.

Read at **`c216d0839e`** (2026-12-04). Every `path:line` below was read at that revision.
Nothing here was run: this is a docs-only lane, and the tests it plans are named, not written.

**Upstream #1243's diff was not reachable.** There is no sibling `sheprd` checkout on this
machine (the fork guard removed the upstream remote; `git remote -v` lists `origin` only), so
the design is built from our side against the record already in the tree: #1243 is
"feat: move Herdr 2 panes and tabs across workspaces, scrollback setting", size M
([`investigations/upstream-snatch-triage-2026-11-30.md`](investigations/upstream-snatch-triage-2026-11-30.md):130),
and its scrollback half was closed with R2 (`notes-chat-lifecycle-design.md` §3, R2). That the
port is designed from our code rather than a diff is the same posture the cluster's earlier
slices took, and the fork's commit messages are the better record where shapes differ.

---

## Verdict

**The move is one app-local document edit plus the layout half that already landed in #402.** It
needs **no new core method**: `Edit::MoveMember` is `Document::remove_member` and
`Document::add_member` applied to one clone of the document and written with **one** `doc.set`.
The structural wall is exactly where the lifecycle note left it — `Edit` fences itself on **one**
workspace (`edit.rs:44,75-81`) — and it comes down by widening that fence from one position to
the set an edit names, not by adding a second write path.

Three answers up front, because they are the ones that get argued:

1. **`Edit::MoveMember { from, to, core_id, terminal_id }`, a single variant** — not a compound
   `[RemoveMember, AddMember]`, because `apply_with` takes one `&Edit` and writes once, and
   because `from` is the *fence*: the intent names where the pane is, so a pane another window
   already moved must refuse rather than be yanked from wherever it now is.
2. **A concurrent rename of either group refuses, deterministically** — the fence is every record
   the edit names, and `Changed` names whichever moved. §5, with the table.
3. **Nothing restarts.** Grouping is presentation. The pane keeps its view `Entity`, its worker,
   its stream and the app-side scrollback; the scripted core sees no `terminal.*` request.

---

## 1. What is there today, measured

| Piece | Where | What it does now |
| --- | --- | --- |
| The document | `crates/spaceport-gpui/src/core_terminals/workspace_document.rs` | `Document` = `schema_version` + `Workspace { id, label, archived, launch_on, members }`; the app's own Core document, named `spaceport` (`:19`) |
| The members | `workspace_document.rs:125-156` | `add_member` (`:125`) refuses a duplicate *in that workspace*; `remove_member` (`:145`) refuses a missing one |
| The guarantee that a move must be atomic | `workspace_document.rs:177-206` | `validate` dedups members **within** a workspace (`:190-202`) and permits the same terminal in two, so a reader can see a half-move |
| The edit alphabet | `edit.rs:13-41` | six variants, each naming one workspace; `Create` is the one whose position must be *absent* |
| The fence | `edit.rs:74-81` | "Only the target workspace may determine this edit's meaning": one record compared between base and latest |
| One CAS write | `edit.rs:104-138` | `change()` runs on a **clone** (`:113-114`), one `doc_set`; a definite conflict gets one rebase (`:120-135`), a second conflict is `Error::Conflict` |
| The app's submission path | `workspace_ui.rs:673-763` | holds `EditGuard` (`:719`), runs `edit::apply` on the `core-workspace-edit` worker (`:734-740`), drains it in `poll_core_workspace_edit` (`:765-813`) |
| The landed layout half (L4) | `core_terminals/tabs.rs:280-364` | `move_core_pane`: one `Store::update` (`:316-331`), split into the destination beside its first pane, remove from the source, view re-keyed (`:344-357`), then `show_core_pane` |
| Where a move is offered now | `core_terminals/menu.rs:117-122`, `:309-330`, `:535-589` | `Action::MoveToTab` → `Page::MoveCorePane`, listing **the same group's** other driven tabs |
| What "another group" means to a window | `browser/store.rs:64-135` | `Scope::Core { hub_core_id, machine_id, document_name }` + a group uuid: one document, one core, one machine |
| Why a destination tab is invisible | `browser/groups_view.rs:495-500` | `show_browser_tab_in` ignores a tab whose `(scope, workspace_id)` is not the key the window shows |
| The group switch a member click performs | `workspace_ui.rs:423-427` | `show_core_group(&key)` then `show_core_pane(tab, terminal)` — the exact sequence a move needs at the end |

What is missing for a cross-group move is therefore not a primitive but the fence: `Edit` cannot
name two records.

## 2. The owner's rulings, and where each lands

| Ruling (2026-12-04) | How this note keeps it | Where |
| --- | --- | --- |
| **`MoveMember` is an app-local document edit**: widen `Edit::disjoint`/`id` to a two-position edit (remove here + add there, atomically, one `Store::update`/one CAS write). No new core method; if the design finds the move must be a core-document operation, stop and say so loudly. | It is app-local, and §3 shows why from the code rather than by assertion. `Document::add_member`/`remove_member` already exist, `apply_with` already writes once from a clone, and the pinned method table has no pane/tab method. **No core method is added, and none is wanted.** | §3, §4 |
| **A concurrent rename of either group rebases or refuses deterministically — pick one.** | **Refuses.** One invariant, six rows, one outcome each: `Changed(<the record that moved>)`. | §5 |
| **Grouping is presentation**: a move never ends, restarts or re-attaches a terminal; the worker keeps the terminal (as #402's L4 does). | The view `Entity` is re-keyed, not rebuilt; `take_ending` is untouched; the source tab never closes because the last pane stays; no `terminal.*` request is sent. A test asserts the scripted core saw none. | §6, §8 |

One correction to the ruling's wording, recorded because it changes a line of code: the atomic
unit is **one CAS write inside `edit::apply`**, not one `Store::update`. The write is a blocking
`doc.set` on a worker (`workspace_ui.rs:734-740`); the layout half is the `Store::update`, and a
move is both, in that order.

## 3. Is the move an app-local document edit? — the ruling checked against the code

Yes, in four steps, each of which a reviewer can re-read:

1. **The document is the app's, not the core's.** `NAME = "spaceport"` (`workspace_document.rs:19`)
   is an opaque `doc.get`/`doc.set` document; the core stores bytes and a version and attaches no
   meaning (`spaceport-core-client/src/method.rs:29-33`). Every semantic refusal in this design
   comes from *our* `Document`, so the app owns the operation.
2. **The two halves already exist as document methods.** `add_member` (`:125`) and `remove_member`
   (`:145`) are public on `Document` and already the whole of `Edit::AddMember`/`RemoveMember`
   (`edit.rs:61,70`). A move is those two calls.
3. **One write is enough, and it is already atomic at the value level.** `apply_with` clones the
   base (`edit.rs:113`), applies `change(&mut desired)` (`:114`), and only then writes the whole
   value (`:115`). A refusal in the second call drops the clone: **nothing is written, and no
   reader ever sees the half-move.** The atomicity the ruling asks for is a property of the
   existing entry point, not something a move has to add.
4. **No core method is needed, and none exists to want.** The pinned table
   (`method.rs:29-50`) carries `doc.get`, `doc.set`, `terminal.label`, `terminal.kill`,
   `terminal.run`, `terminal.attach` — and no pane or tab method at all. A cross-group move is
   `doc.get` + **one** `doc.set`. Ruling 1's stop condition does not fire.

**So: do not rewrite child #369, and do not add a core method.** If a reviewer argues the core
should own the move, the answer is step 1: the document's meaning is ours, and a core method
would have to learn it.

## 4. The edit: `MoveMember`, and what `disjoint` becomes

### 4.1 The variant

```rust
MoveMember {
    from: Uuid,          // the group that counts the member now
    to: Uuid,            // the group it lands in
    core_id: String,
    terminal_id: String,
},
```

`sorted` into the enum between `Delete` and `RemoveMember` (`edit.rs:14-40` is `keep-sorted`).

```rust
Self::MoveMember { from, to, core_id, terminal_id } => {
    document.remove_member(*from, core_id, terminal_id)?;
    document.add_member(*to, core_id, terminal_id)
}
```

Two calls, one clone, one write. `remove` first so a broken fence reports `MissingTerminalRef` at
the source — the position the user named — rather than a duplicate at the destination. (Order is
otherwise invisible: both calls mutate the same unpublished clone.)

### 4.2 Why a single variant rather than a compound `[RemoveMember, AddMember]`

| Reason | Evidence |
| --- | --- |
| **The pair must be unrepresentable apart.** `apply_with` takes `&Edit`, applies it to one clone, and writes once. A `Vec<Edit>`/`[Edit; 2]` needs a second entry point that loops — and then "remove accepted, add refused" is a state someone can write. | `edit.rs:104-138` |
| **`from` is the fence.** `RemoveMember` alone says nothing about where the pane *was*; an `AddMember` alone cannot refuse when another window already moved the pane to `C`. The user's intent named `from`, so the edit names it. | §5 table, row "the same terminal moved by another window" |
| **One meaning, one fence.** A compound gives each half its own `disjoint` decision, so one gesture would answer two different refusals with two different codes. | `edit.rs:74-81` |
| **One refusal code the app already words.** `Error::Changed(position)` → `core-workspace-changed` ("Core groups changed. Close and reopen…"). A compound would need a second sentence for "the source moved" and a third for "the destination did". | `error.rs:11-12`, `core-workspace.ftl:24` |

### 4.3 `Edit::id()` becomes `Edit::positions()`, and `disjoint` becomes `conflict`

`id()` (`edit.rs:44-53`) exists only to serve `disjoint()` and the `Changed(edit.id())` at
`edit.rs:123`; nothing outside `edit.rs` calls it. So it is replaced, not duplicated:

```rust
/// The workspace positions an edit's meaning depends on: the one record it
/// changes, or, for a move, the record it takes the member from and the one it
/// gives it to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Positions {
    One(Uuid),
    Two { from: Uuid, to: Uuid },
}

impl Positions {
    /// In the order a refusal should name: a move's source before its destination.
    fn ids(self) -> impl Iterator<Item = Uuid> { /* [Option<Uuid>; 2] */ }
}
```

```rust
/// The position whose record moved since `base`, if any. `None` means the
/// rebase is safe and the edit still means what it meant.
fn conflict(&self, base: &Document, latest: &Document) -> Option<Uuid> {
    let closing = matches!(self, Self::Create { .. });
    self.positions().ids().find(|id| {
        let before = record(base, *id);
        let after = record(latest, *id);
        if closing { after.is_some() } else { before != after }
    })
}
```

and at `apply_with`'s conflict arm (`:120-124`) the bool test becomes:

```rust
if let Some(changed) = edit.conflict(&base.value, &latest.value) {
    return Err(Error::Changed(changed));
}
```

The refusal restates itself in the error rather than rescanning for the id, which is the only
functional difference from `disjoint` beyond the widening: the six existing edits behave exactly
as they do today, because each returns `Positions::One`.

`from == to` needs a home. `change()` returns `workspace_document::Result`, so the variant cannot
live in `edit::Error` and be raised from `change()` without two mutually recursive `Error` enums
(which do not compile). It is checked **before the document is touched**:

```rust
// edit::Error
#[error("a pane cannot move to the group it is already in")]
SameWorkspace,

// Edit, called as apply_with's first line
fn check(&self) -> Result<()> {
    match self {
        Self::MoveMember { from, to, .. } if from == to => Err(Error::SameWorkspace),
        _ => Ok(()),
    }
}
```

Raised as `edit::Error::SameWorkspace`, tested with zero reads and zero writes, and unreachable
from the UI (§7 excludes the source group from the rows).

### 4.4 The new invariant, spelled

> **An edit is fenced at every workspace position it names.**
>
> `Edit::disjoint` — "Only the target workspace may determine this edit's meaning" — asked
> whether the *one* workspace an edit named still read as it did. That predicate was never about
> disjointness *between* positions; it was about the records that determine meaning. Widened, the
> sentence is: **every workspace an edit names must read exactly as it did in the base, except
> `Create`, whose position must still be free.** A move names two records; its two positions are
> not two fences but one fence over a pair, and **either record can refuse the rebase**.
>
> Consequences worth naming, because they are what a reviewer will check:
>
> - `Changed(position)` is deterministic: the first position, in `from`-then-`to` order, whose
>   record differs. A move's refusal therefore names its source when the source moved and its
>   destination when the destination did — never "the" workspace.
> - The fence is stronger than the edit needs *at rest* — a move does not read `label` — and that
>   is deliberate: §5.
> - Both positions are compared against **the same `latest`**, read once, so a move cannot be
>   fenced against two different versions of the document.

## 5. Concurrent renames: refuse, and the table

### 5.1 The refusal table (one write, every refusal)

| # | Situation | Refused by | Typed error | The app says |
| --- | --- | --- | --- | --- |
| 1 | `from == to` | `Edit::check`, before any read or write | `edit::Error::SameWorkspace` | never offered (§7) |
| 2 | the member is not in `from` | `Document::remove_member` (`workspace_document.rs:145-156`) | `MissingTerminalRef` | the edit's own text, bounded |
| 3 | `to` already holds the member | `Document::add_member` (`:125-143`) | `DuplicateTerminalRef` | ditto; the rows exclude such a group (§7) |
| 4 | `from` or `to` is gone from the document | `find_mut` (`:170-175`) | `MissingWorkspace(id)` | ditto |
| 5 | a concurrent write changed either record | `Edit::conflict` | `edit::Error::Changed(position)` | `core-workspace-changed` |
| 6 | the rebased write conflicts again | `apply_with:132` | `edit::Error::Conflict` | `core-workspace-uncertain`, guard held |
| 7 | the write timed out or its answer was malformed | `write_error` (`:140-163`) | `WriteUnknown { version }` | `core-workspace-unknown`, guard held |

### 5.2 The concurrent-change table (deterministic)

Each row is a test in §9. "Rebase" means the edit is re-applied to `latest` and both effects
survive in one more write.

| Another writer changed | Outcome | Error |
| --- | --- | --- |
| nothing | one write; version = base + 1 | — |
| a third group created, renamed, archived or deleted | **rebase**; both effects kept | — |
| `from`'s label (a rename) | **refuse** | `Changed(from)` |
| `to`'s label (a rename) | **refuse** | `Changed(to)` |
| `from`'s or `to`'s `archived` flag or `launch_on` | refuse | `Changed(that position)` |
| another terminal added to or removed from `to` | refuse | `Changed(to)` |
| another terminal added to or removed from `from` | refuse | `Changed(from)` |
| the moving member removed from `from` | refuse | `Changed(from)` |
| the moving member added to `to` (a duplicate) | refuse | `Changed(to)` |
| **the same terminal moved by another window** | refuse | `Changed(from)` |
| a rewrite that leaves both records equal but the member gone | refuse in `change()` | `MissingTerminalRef` |
| a second conflict during the rebase write | refuse, guard held | `Conflict` |

The records-equal row is **not a state a concurrent writer can produce** — equal records imply
the member is present in `from`, and if it were actually gone, `from`'s record would differ and
`Changed(from)` would fire first. It is tabled as the floor underneath the comparison:
`change()` re-runs on the merged value and is tested directly, so the widening never depends on
the record comparison alone.

### 5.3 Why refuse rather than rebase over a rename

1. **One invariant, not two.** Rebasing over a rename requires the claim "a move reads only
   `members`", which is a statement about `Workspace`'s field set — `label`, `archived`,
   `launch_on`, `members`, plus whatever a future schema adds. The record comparison makes no such
   claim and cannot silently become false when a field is added that a move *must* respect.
2. **Consistency with the six edits that already exist.** `Edit::AddMember` refuses today when its
   target record changed, and a rename is a record change: `edit/tests.rs:44-56` asserts exactly
   that ("membership rebases only when the target group is unchanged"). Two spellings of "put a
   pane in a group" with two different tolerances would be two behaviours to remember.
3. **The recovery is one keystroke.** `core-workspace-changed` already exists, the move page is
   one row from reopening, and the refuse path sends no terminal request. Rebase-over-rename buys
   a rare extra click in a two-window scenario and pays for it with the field-set argument above.
4. **Determinism is free.** Every row of §5.2 has one outcome with no dependence on *which* field
   changed or on the order the two records are examined.

**Accepted consequence, stated so nobody re-derives it as a bug:** a *busy* destination group — a
second window adding an unrelated pane to it between our read and our write — refuses our move.
That is the tolerance `AddMember` already has, and the fix is the same: try again.

## 6. The pane's app-local layout

### 6.1 What the landed L4 half already does, unchanged

`move_core_pane` (`tabs.rs:280-364`) is exactly the right function and stays the only place a pane
changes tab:

- refuses when `from == to` (`:288`), when either tab only mirrors, when the source holds one pane
  (`:294-297` — "The last pane of a tab stays"), when the pane is not in the source tree, and when
  the destination mirrors;
- reads the pane's neighbour in the source **before** it leaves (`:305-314`), so the source tab's
  active pane and zoom are repaired afterwards;
- performs the whole tree change in **one** `Store::update` (`:316-331`): split into the
  destination beside its first pane (`panes.split(&at, Axis::Row, terminal.clone())`), then remove from
  the source, and if the remove loses, remove it from the destination again — "a pane in neither
  tab would run on, unseen";
- **re-keys the view** (`:344-357`): `views.remove(&(from, terminal))` then
  `views.insert((to, terminal), view)`, so the same `Entity` — and with it the worker, the stream
  and the app-side scrollback (`hub.rs:15`, 10 000 lines) — follows the pane (comment at `:344-345`);
- ends with `show_core_pane` (`sidebar.rs:162-177`).

Cross-group adds **no** new refusal and **no** new tree operation. The rect trees are the same
operation in both cases: the destination tab's tree gains the pane beside its first pane, the
source tab's tree loses it and is re-fitted by `spaceport-panes`' own layout, exactly as a
same-group move does. Nothing in `spaceport-panes` (`lib.rs:465,479,513,523`) changes.

### 6.2 The one thing cross-group adds: the group switch

`show_browser_tab_in` returns early for a tab whose `(scope, workspace_id)` is not what the window
shows (`groups_view.rs:495-500`), and `active_browser_key` is the selected core group's key
(`browser/view.rs:65-70`). So without a switch, `show_core_pane` would land on nothing and the
pane would appear to vanish. `move_core_pane` gains, after it has resolved the destination tab
and **before** its `Store::update`:

```rust
// A destination tab of another group is shown before the pane arrives, or
// show_core_pane lands on a strip this window is not showing.
let to_group = store.get(to).and_then(Tab::core_group);
if let Some(key) = &to_group
    && self.selected_core_group() != Some(key)
    && !self.core_group_available(key, cx)
{
    return false;   // the document write has confirmed; the disagreement
                    // §6.3 describes holds until the sidebar repairs it
}
```

and immediately before the final `show_core_pane`:

```rust
// The write has confirmed by now, so the switch failing is the same
// disagreement: the layout waits for the sidebar's ± repair. An ignored
// false would lay the pane out on a strip this window is not showing,
// which is the failure this switch exists to prevent.
if let Some(key) = &to_group
    && !self.show_core_group(key, cx)
{
    return false;
}
```

`show_core_group` (`workspace_ui.rs:283-304`) is the same call the sidebar's member click makes
before showing a member in another group (`:423-427`) and the same one a Go To core row's
activation uses — so the move ends with the sequence a navigation to that pane would use; the
switch can refuse (core disabled, the group left the document, `bind_exact`), every other
production caller checks its `bool`, and this note's snippet does too. The switch also yanks the
window to the destination group even if the user switched groups while the write ran — that is
intended: the move's one legible outcome is the pane in its new group.

### 6.3 Order of operations, and the one-tick window

Following the lifecycle note's Q6 recommendation — **never show a membership the document does not
hold** — a cross-group move is:

1. the move page's row is picked; the menu closes (`pick_core_move`, `menu.rs:359-379`);
2. `MoveMember` is built from the two tabs' `core_group().group_id()` and the hub's observed core
   id (validated the way `toggle_core_workspace_member` validates, `workspace_ui.rs:354-362`);
   `from` is the **source tab's** group, `to` the **destination tab's**;
3. `submit_core_workspace_edit` (`:673`) runs `edit::apply` on the `core-workspace-edit` worker
   (spawned at `:734-740`, the call at `:737`) under `EditGuard` (`:719`), whose `dismiss_page`
   match (`:724-731`) gains `MoveMember => None`;
4. `poll_core_workspace_edit` (`:765`) sees `Ok(())` and only then calls `move_core_pane` — which
   switches the group and shows the pane. On `Err`, nothing moves and the reason flashes.

`Pending` (`workspace_ui.rs:67-71`) gains one field — `movement: Option<Movement>`, a pane move
whose layout waits for the document write to confirm (`from`, `to`, `terminal`) — and
`dismiss_page` stays `None` for a move (the menu already closed), so the `Ok(())` arm is: apply
the pending `Movement` if there is one, then notify.

**The one-tick window, stated plainly.** Between the confirmed write and the next tick, the
document says the member is in `to` while the pane is still in `from`'s tab. If the destination
tab closes in that tick (another window), `move_core_pane` returns `false`, the window flashes
`core-terminals-move-failed`, and the disagreement stays until the sidebar's `+`/`−` rows repair
it in one click. Nothing is lost and no terminal is touched; the window is one tick wide, and the
alternative — laying the pane out first and rolling back a document write — is a rollback path the
app does not have anywhere today (Q6's second option, still rejected). A stale observation (or a
group that left the document) between the write and the settle lands in the same window:
`move_core_pane`'s destination-availability pre-check answers `false` after the write confirmed.
No pick-time check can close this — the state can change after any check — and every concurrent
*document* change is already refused by the fence with nothing written; the repair is the same ±
rows. The same-group switch skips itself when the group is already shown, so a same-group move
under a stale observation still succeeds and flashes nothing (the note's §7.2 sentence). The
sidebar's member *open* click is not the repair: it opens a second attached view rather than
adopting the moved pane, so closing the stale source pane afterwards would end a terminal the new
view watches — the ± toggles are the repair.

`EditGuard::begin` refuses a second document edit while one is pending, so two moves in this
window cannot interleave; another window's move is fenced at both positions (§5.2).

## 7. The UI surface

### 7.1 Extend the pane menu's existing Move row and its existing page

No new `Page` variant (`spaceport-menu/src/page.rs:42`), no new `Action` (`menu.rs:62`), no new
menu. The row is `pane-menu-move-to` ("Move to…") and the page is `Page::MoveCorePane`
(`menu.rs:331-337`), so the popup chrome's anchored-page sets (`chrome/render.rs:153,228`), its
key router (`chrome/keys.rs:70`) and its title (`page_title.rs:57`) are untouched — which is worth
saying because #402's reviewer had to add the page to all of those when it was new.

The precedent is the one S12/S13 followed: extend Herdr's own surface rather than add a core-only
one. Herdr 1's own picker is a single flat page listing every place a pane can go, with rows read
as `workspace › tab` (`pane_menu/moves.rs:24-84`). This is that shape, one level down.

### 7.2 The rows: widen `core_move_targets`

`core_move_targets` (`menu.rs:309-330`) currently filters `store.in_workspace(&held.scope,
&held.workspace_id)`. It widens to every tab of **the same scope**, keeping every existing filter:

| Filter | Why it stays |
| --- | --- |
| `tab.scope == held.scope` | One document: same core, machine and document name (`store.rs:64-135`). A move across cores or machines would be two documents and two CAS writes, so it is not this slice's move (§8). |
| `matches!(&tab.location, Some(Location::CoreTerminal { observe: false, .. }))` | Unchanged from L4: a mirror only watches, so a pane moved into it would never be typed into; a browser tab is not a place a terminal lives. |
| `tab.id != source` | The tab it is in. |
| **cross-group only:** the destination group parses, exists in the shared observation, and does not already hold the member | The shared observation must be `Access::Ready`/`projection.fresh()` (`workspace_ui.rs:148-163`, `:676-689`) — there is no per-page-open read, and adding a blocking read on the UI thread is forbidden. The edit refuses otherwise (§5 rows 3–4). The source group's rows need no document, so a same-group move keeps working when the observation is stale — a degradation, not a regression. |
| **cross-group only:** the pane's own group counts it a member | Otherwise there is nothing to move, and the sidebar's `+` is the right row. |
| `panes.len() > 1` on the source tab | L4's rule: the last pane stays until its tab closes (`tabs.rs:294-297`). The lifecycle note's §5.5 test bullet "the source tab closes" predates that landed rule and is stale; this slice keeps the pane's source tab open, and the parent note's test bullet is superseded by this one. |
| row order, then `.take(50)` | Same-group rows first (the natural reading of §7.3), then other groups' rows in the store's tab order; the cap is applied **after** ordering so one crowded group cannot cut the cross-group rows the slice exists to offer. `core_move_targets` is uncapped today (up to 255 other tabs; `MAX_TABS` is 256, `store.rs:17`), so the cap is a deliberate new bound, like the sidebar's group and member lists (`workspace_ui/render.rs:59,202,303`). |

An **already-archived** destination group is not excluded: `add_member` does not check
`archived` (`workspace_document.rs:125-143`), and only a *concurrent* archive refuses
(`Changed(to)`). The row stays — the group can be unarchived and the edit is honest — which is a
choice, stated here so the implementer does not invent one.

The `Action::MoveToTab` gate (`menu.rs:117-122`) is unchanged in code and grows in meaning: today
a lone tab of two panes has no Move row because its group has no other tab; after the widening it
does, which is the hole this slice fills.

### 7.3 Row labels

`render_core_move` (`menu.rs:535-589`) keeps `drawn_label(held)` for **this** group's rows and
reads `group › tab` for another group's, joining the document's `Workspace::label` with the tab's
drawn label through `crate::direction::glyph("\u{203a}")` — the glyph Herdr 1's picker uses so
the row mirrors in a right-to-left language. Two tabs with the same title in two groups are then
distinguishable, which is the whole reason the group is named. **No new Fluent message**: the
heading (`pane-menu-move-heading`) and both labels are data.

### 7.4 Folded or filtered destination groups — the answers for this app

There is no fold and no filter over core groups. The equivalent facts, and what each means:

| The app's version of "folded/filtered" | What the move does |
| --- | --- |
| **The window shows one group at a time.** `active_browser_key` is the selected group's key (`browser/view.rs:65-70`), and `show_browser_tab_in` silently ignores a tab from another group (`groups_view.rs:495-500`). | A destination is never on screen while the page is open, so the row must name its group (§7.3) and the window must switch to the destination group when the move lands (§6.2). The user's next frame is the pane in its new group — the only outcome that makes the move legible. |
| **A group this window cannot address.** `core_group_workspace` returns `None` when the backend is lost or belongs to another core (`workspace_ui.rs:262-275`), and a label that has left the document has no `Workspace`. | Not a row. The edit would refuse `MissingWorkspace`. |
| **A group with no driven tab.** It has no place to put a pane. | Not a row — and not a dead end: the existing "select the group in the sidebar, then New Tab" path starts a terminal in the selected group (`new_core_terminal` reads `active_browser_key`, `core_terminals.rs:508-537`). **Rejected alternative:** one row per group that opens a tab when the group has none. It loses the tab choice L4 gives the user, and it moves `too-many-tabs` into the move path for the sake of a case two clicks already cover. **This narrows the parent design on purpose**: the lifecycle note's §5.5 point 3 offers "join a driven tab already in the target group **or open one there**"; this slice takes the first half only, and the open-one branch stays available to a later slice if a group with no driven tab ever needs one. |
| **The 50-row caps** (`workspace_ui/render.rs:59,202,303`). | The move page caps at 50 the same way. |

### 7.5 Keyboard, pointer, and the pick

`core_menu_key`'s page walk (`menu.rs:470-528`: `up`/`down`/`enter`, wrapping, Escape closes) and
the rows' hover/click (`menu.rs:640-657`) are unchanged — only how many rows exist and what they
say changes. `submit_core_move` (`:340-357`) keeps indexing `core_move_targets`; `pick_core_move`
(`:359-379`) gains one branch:

- the destination tab is in the source tab's group → today's synchronous `move_core_pane`, with
  `core-terminals-move-failed` on `false`;
- a different group → §6.3's document write, and the layout follows the answer. No immediate
  failure flash for the **in-flight write** (the answer is not in yet) and no "moving…" row state:
  a document write is one tick, so a progress line would be a flicker. Herdr 1 keeps its menu open
  saying "Moving pane…" only because its move runs the `herdr` CLI. The **synchronous
  pre-submit refusals** are different — observation not fresh, no/lost backend,
  `EditGuard::begin` refused are definite answers at submit time. `submit_core_workspace_edit`
  sets `self.menu.error` for them, but `pick_core_move` has already dismissed the menu, so the
  arm drains it the way `toggle_core_workspace_member` does
  (`if let Some(error) = self.menu.error.take() { self.show_flash(…) }`) — §9.3 pins that a
  stale-at-submit cross-group pick flashes rather than doing nothing.

## 8. What does not happen

- **No core method.** The pinned table (`method.rs:29-50`) is unchanged; the move is `doc.get` +
  one `doc.set`. The slice's decision-5 stop condition did not fire (§3).
- **Nothing restarts or re-attaches.** No `terminal.run`, `terminal.kill` or `terminal.attach` is
  issued from this path; the only Core traffic is the document. Grouping is presentation —
  `workspace_document.rs:1-2`: "This module changes view metadata only; terminal processes remain
  Core-owned." A test asserts the scripted core receives no `terminal.*` request.
- **No scrollback loss.** The pane's view `Entity` — the thing holding the app-side 10 000-line
  scrollback (`hub.rs:15`) — is re-keyed by `move_core_pane` rather than rebuilt (`tabs.rs:344-357`).
  The terminal's own stream is untouched, so there is no re-attach and no history to ask for again.
- **No terminal ends.** The source tab never closes on a move (the last pane stays), so `Store`'s
  `take_ending` (`store.rs:469-486`) is never reached from this path.
- **No activation fence, no `NavigationTarget`.** `Fence`, `Transition` and `NavigationTarget`
  live under `endpoint/` and `spaceport-activation` for the Herdr 1 surface path, and nothing
  under `core_terminals/` names them (`browser/groups_view.rs` does name `NavigationTarget`, for
  Herdr tab picks — the move's switch path is `show_core_group` + `show_core_pane`, not
  navigation). The window switches group and shows a tab exactly as a sidebar row click or a Go
  To core row does.
- **No tab is created.** No `Store::open_core`, no `Purpose::Tab` (§7.4).
- **No Go To change and no drag.** Go To navigates (`Action::Core`); the sidebar's drags reorder
  workspaces and devices and know nothing of panes. A cross-group pane drag would be a new gesture
  surface, not a slice.
- **No cross-core or cross-machine move.** Two documents, two CAS writes, no atomicity —
  deliberately out of scope, and `Scope` equality already makes it unrepresentable as one edit.
- **No CLI command.** Nothing here is something a script should ask for; `spaceport tab
  focus|close` already covers core terminal tabs (`docs/cli.md:132-138`).

## 9. Test plan

Three layers, plus the one live case. The one-fixture rule stands: `core_terminals/tests/
scripted_core.rs` is **the** peer and it is extended, not duplicated.

### 9.1 Document edits — `workspace_document/edit/tests/move_member.rs` (new topic file)

`use super::*;`, no core, no socket, no window.

| Test | Asserts |
| --- | --- |
| `a_move_takes_the_member_from_one_group_and_gives_it_to_the_other` | one `write` call; the value written has the member gone from `from` and present in `to`; version = base + 1 |
| `a_move_to_the_same_group_never_reads_or_writes` | `edit::Error::SameWorkspace`, zero `read_latest`, zero `write` |
| `a_move_needs_the_member_in_its_source_group` | `MissingTerminalRef`, zero writes |
| `a_move_refuses_a_group_that_already_holds_it` | `DuplicateTerminalRef` |
| `a_move_refuses_a_group_the_document_does_not_have` | `MissingWorkspace(id)` for `from` and for `to` |
| `positions_name_a_move_source_first` | six single-position edits; the move returns both, `from` before `to` |
| `a_rename_of_either_group_refuses_the_move` | `Changed(from)` and `Changed(to)`, one test body, two cases |
| `a_third_group_created_rebases_the_move` | rebase happens, both effects kept, two writes |
| `an_added_terminal_in_either_group_refuses_the_move` | `Changed(that position)` |
| `a_same_terminal_moved_by_another_window_refuses_the_move` | `Changed(from)` |
| `an_archived_destination_refuses_the_move` | `Changed(to)` |
| `a_second_conflict_after_the_rebase_is_a_conflict` | `Error::Conflict`, no third write |
| `the_six_existing_edits_keep_their_outcome` | the ported `disjoint` tests, unchanged in meaning |

`edit/tests.rs`'s three rebase tests (`:13,:28,:44`) port from `disjoint(..)` to
`conflict(..).is_none()` / `== Some(id)` and keep their names, which still say what they mean.

### 9.2 Layout — `core_terminals/tests/move_to_group.rs` (new, same shape as `tests/move_to_tab.rs`)

Uses `fixture_core_window`, `show_for_test`, `observation::set_document_for_test_as` and
`Store::update(store.open_core(..))` — the fixtures `move_to_tab.rs:37-60` and
`workspace_ui/tests.rs:16-45` already use. **Two of the refusal tests need the scripted core**, not
the show-only fixture: `a_cross_group_move_sends_no_terminal_request` observes the peer, and
`a_refused_move_leaves_the_pane_where_it_was` needs a writer that accepts `doc.set`, injects a
concurrent change, and returns a version conflict that rebases into `Changed(to)` — more than the
happy-path document helper §10 budgets, feasible within the one-fixture rule (extended, not
duplicated).

| Test | Asserts |
| --- | --- |
| `a_pane_moves_into_a_tab_of_another_group` | destination tree gains it beside its first pane, source keeps its other pane, the window's selected group is the destination, the pane is that tab's active pane |
| `a_moved_pane_keeps_its_view_and_its_worker` | the view `Entity` id is the same before and after |
| `a_mirror_group_is_not_a_destination` / `a_group_with_no_driven_tab_is_not_a_destination` | no row, `pick_core_move` refuses |
| `the_last_pane_of_a_tab_is_not_offered` | no Move row (L4's rule, unchanged) |
| `a_cross_group_move_sends_no_terminal_request` | scripted core: the only request is `doc.set`; no `terminal.run|kill|attach` |
| `a_pane_its_group_does_not_count_offers_no_cross_group_row` | the `+` row is the way in, not the move |

### 9.3 Headless UI — `core_terminals/tests/menus.rs` (extended) or the same new file

| Test | Asserts |
| --- | --- |
| `the_move_page_names_another_groups_tab_by_its_group` | a cross-group row reads `group › tab`; this group's rows read the tab alone |
| `picking_a_cross_group_row_writes_the_document_before_it_moves` | the scripted `doc.set` body carries `from`/`to`; the pane has **not** moved at that instant |
| `a_confirmed_move_lays_the_pane_out_and_shows_its_group` | after `poll_core_workspace_edit` with `Ok(())`: tree moved, selected group switched, pane active |
| `a_refused_move_leaves_the_pane_where_it_was` | after `Err(Changed(to))`: no tree change, `core-workspace-changed` flashed |
| `a_stale_document_offers_only_this_groups_tabs` | the degradation in §7.2 |
| `a_stale_at_submit_cross_group_pick_flashes` | a pick refused synchronously (stale observation) with the menu gone flashes its reason instead of doing nothing — the §7.5 drain |
| `a_destination_tab_closed_in_the_one_tick_window_flashes` | the §6.3 window: the write confirmed, then `move_core_pane` answers false (tab closed) — flash, document/layout disagreement stated, repaired by the sidebar's ± rows |

### 9.4 Live (opt-in)

One `#[ignore]` case in `workspace_document/edit/tests/live.rs`: an **uncontended** move on a
real herdr-core advances the document version by **exactly one** (`just test-core
/path/to/herdr-core`), which is the assertion that says a move is not two writes. A rebase is
two writes by design (§5.2), so the assertion is scoped to the no-conflict path — or, run
uncontended, asserted as one write per attempt.

### 9.5 Commands, and what is deferred

```sh
cargo test -p spaceport-gpui core_terminals::workspace_document   # 9.1, pure
cargo test -p spaceport-gpui core_terminals::tests::move_to_group # 9.2
cargo test -p spaceport-gpui core_terminals::tests::menus         # 9.3
cargo test -p spaceport-gpui core_terminals::tests::move_to_tab
just lint && just check-file-size
```

Deferred to CI: `just ci`, the Windows legs (no `cfg` gate is touched), and 9.4's core run.

## 10. Size estimate and done-when

| File | Change | Lines |
| --- | --- | --- |
| `workspace_document/edit.rs` | `MoveMember`, `check`, `Positions`, `conflict` for `id`/`disjoint` | +45 −12 |
| `workspace_document/edit/error.rs` | `SameWorkspace` | +3 |
| `workspace_document/edit/tests.rs` | port three rebase tests | ±10 |
| `workspace_document/edit/tests/move_member.rs` | new | ~200 |
| `workspace_document/edit/tests/live.rs` | one ignored case | +40 |
| `core_terminals/workspace_ui/move.rs` | new: submission, `Movement`, completion | ~110 |
| `core_terminals/workspace_ui.rs` | `mod move`, `Pending.movement`, the `Ok(())` arm | +25 |
| `core_terminals/menu.rs` | widen `core_move_targets`, `group › tab` labels, `pick_core_move` branch | +55 −15 |
| `core_terminals/tabs.rs` | the group switch in `move_core_pane` | +12 |
| `core_terminals/tests/scripted_core.rs` | a `doc.get`/`doc.set` helper | +25 |
| `core_terminals/tests/move_to_group.rs` | new | ~220 |

**≈ 745 lines, M–L, one PR.** Two thirds are the two new test files; the production half is
~275 lines across six files. `workspace_ui.rs` is at 838 and gains ~25 — comfortably under the
1 000-line ceiling, so the ceiling does not force `workspace_ui/move.rs`; the split is chosen
because the submission/completion pair is one coherent responsibility.

**Done when:**

1. one `doc.set` moves a member between two groups, and a test proves exactly one write;
2. a concurrent rename of **either** group refuses with `Changed(that position)`, and the §5.2
   table exists one test per row;
3. a pane moves from a tab of group A into a tab of group B, the window ends up showing B with the
   pane active, and the scripted core saw no `terminal.*` request and no `terminal.kill`;
4. `Edit::id` no longer exists — the fence is `positions`/`conflict`, and the six existing edits
   are unchanged in behaviour (their tests pass unmodified in meaning);
5. no new `Page`, no new core method (`method.rs` untouched), no new Fluent message;
6. `just lint` and `just check-file-size` are clean, and the new tests live in their module's
   `tests/` as topic files.

## 11. Decisions a reviewer may want to overturn

These are the calls the rulings left open. Each is one line of code to change, so they are worth
arguing now rather than in review.

1. **Refuse, don't rebase, on a concurrent rename** (§5.3). Reversing it means replacing the record
   comparison for `MoveMember` with a relation-level predicate — "the member is still in `from` and
   still absent from `to`" — and accepting that `AddMember` and `MoveMember` then have different
   tolerances. That is a defensible design; it is not the smaller one.
2. **Destination rows are tabs, not groups** (§7.4). One row per group would be a shorter page and
   a simpler label, and would need a "open a tab there" branch with its `too-many-tabs` failure.
3. **The layout follows the write**, so there is one tick where the document has moved and the pane
   has not (§6.3). The alternative — move first, undo on refusal — needs a rollback path that does
   not exist anywhere in the app, and it can show a membership the document refuses.
4. **No progress state while the write is in flight** (§7.5). If a reviewer wants one, the cheap
   version is `core-workspace-editing` reused as a menu line before the menu closes — but the menu
   is already gone at that point, so it would be a flash instead.

## 12. Sources

- [`notes-chat-lifecycle-design.md`](notes-chat-lifecycle-design.md) — §5.5 (the L5 design this
  note finishes), §7's L5 row, and the five rules the slices must not break.
- [`notes-backlog-2026-11-26.md`](notes-backlog-2026-11-26.md):87,102 — S6's step 4 and S14.
- [`notes-settings-controls-disposition.md`](notes-settings-controls-disposition.md) — the shape
  this note follows.
- [`investigations/upstream-snatch-triage-2026-11-30.md`](investigations/upstream-snatch-triage-2026-11-30.md):130
  — #1243 as filed (its scrollback half closed with R2).
- Code read at `c216d0839e`: `core_terminals/workspace_document{,.rs}`, `workspace_document/edit{,/error.rs}`,
  `core_terminals/{menu,tabs,workspace_ui,sidebar}.rs`, `workspace_ui/render.rs`, `observation.rs`,
  `browser/{store,groups_view,view}.rs`, `panes.rs`, `pane_menu/moves.rs`,
  `spaceport-menu/src/{page,page_title}.rs`, `spaceport-core-client/src/method.rs`,
  `spaceport-panes/src/lib.rs`, `crates/spaceport-i18n/locales/en-US/core-*.ftl`, `pane-menu.ftl`.
- Merges: #388 and #399 (R5 steps 1–2), #402 (step 3 — the L4 half this reuses), #403, #413.
