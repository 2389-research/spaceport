# T13 push pairing, key custody and revocation — protocol sketch

**Status: the independent D76 protocol review
([verdict](https://github.com/2389-research/spaceport/issues/592#issuecomment-8231046357),
`douglas.r.sutton`) approved this sketch with seven required clarifications and
four added vectors. Those clarifications, the vectors and the reviewer's
verdicts are folded in below; no reviewer re-verification of the fold is
claimed, and the §13 decisions stay open until the owner assigns them.**
Nothing here is implemented, deployed or proved. The sketch serves gap
**G-PUSH-CRYPTO** under task T13, requirement SP-027, decision D76 and
[the G-PUSH-CRYPTO record](../plan/gaps.json) — issue
[#592](https://github.com/2389-research/spaceport/issues/592) of epic
[#337](https://github.com/2389-research/spaceport/issues/337).

The gap asks for two things: a written protocol sketch with negative
replay/rollback/revocation vectors, and a per-platform desktop secret-storage
proof. This file holds the sketch, the vector list and the proof procedure. The
vectors have not run, because no implementation exists yet. The storage proof
has not run either. Both stay owed, and G-PUSH-CRYPTO stays open.

No acceptance leg ran. A56–A59 stay `not_run`. This record advances no leg, adds
no crate, writes no relay, requests no Apple credential and changes no client
code.

Read at `origin/main` `4a69066bd0`, 2026-12-17.

## 1. What the decisions fix, and what this sketch may still choose

Fixed, not open:

| Clause | Source |
| --- | --- |
| Publishing is optional, outbound-only and default-off. The running GPUI client is the only publisher. | SP-027, D76 |
| The relay stores ciphertext only and never receives decryption keys. | SP-027, D76 |
| Pairing is explicit, revocable and QR-based, and binds desktop and phone identities to the pairing transcript. | SP-027, D76 |
| Freshness is enforced on the device with per-stream monotonic sequence and epoch rejection. | SP-027 |
| One publisher serves one paired phone. Multi-window arbitration stays inside one app-level publisher. | SP-027, D76 |
| The relay is a Cloudflare Worker plus a Durable Object per pair, and the protocol stays portable enough to self-host. | #337, #596; hosting still subject to #594 |
| The Spaceport desktop issues and revokes the pair-scoped credentials. | #337, #592 |
| APNs capability, provider transport and encrypted ActivityKit rendering stay open gates. No credential is created here. | G-PUSH-TRANSPORT, #594, G-PUSH-ACTIVITY |

Still open, and marked as such in §13: primitive set and crates, the skew
window, snapshot TTL and size, epoch authority on the phone side, the Windows
storage API, and whether a headless Linux session may pair at all.

## 2. Actors and trust boundaries

| Actor | Trusted for | Never trusted for |
| --- | --- | --- |
| The user | Consent to pair, to publish and to revoke | — |
| Spaceport desktop client | Owning pair keys, issuing and revoking credentials, choosing what to publish | Anything outside its own pair |
| The phone app and its extensions | Holding receiver keys, decrypting, enforcing the freshness floor | Authorising what the desktop publishes |
| The relay (Worker plus Durable Object) | Routing ciphertext, holding device tokens, sending bounded APNs requests | Reading plaintext, minting pairs, minting credentials, replacing keys |
| Apple APNs and the OS | Delivering a push to the device, scheduling the widget | Secrecy of a payload it can see |
| The QR display and the camera | Carrying the pairing secret and fingerprints one way | Anything after pairing |
| Herdr 1 and its terminals | Session truth the publisher reads | Any part of this path |

The trust anchor is the QR code. The user reads it from their own desktop
screen into their own phone camera, and the relay is not on that channel. The
relay sees only `pair_id` and ciphertext. It can drop, delay or replay a
message; it cannot read one, alter one undetected or swap a key.

The relay is a hostile-but-required party for confidentiality. It is a fully
trusted party for availability: if it stops, no push arrives. Losing the relay
costs delivery and nothing else, because every secret lives on the two devices.

## 3. Identities and keys

Every key has one purpose and one owner. No key is reused for a second purpose.

| Key | Where it is generated | Lifetime | Purpose |
| --- | --- | --- | --- |
| Pairing secret, 32 random bytes | Desktop, at pairing start | One pairing attempt; discarded after confirmation | Authenticates the QR transcript. Used as the HPKE pre-shared key and as the HMAC key for registration and confirmation. |
| Desktop signing key, Ed25519 | Desktop, at pair creation | The life of the pair | Signs every relay request from the desktop, every credential it issues and every revocation. Its public key is pinned by the phone at pairing. |
| Phone signing key, Ed25519 | Phone, at pairing | The life of the pair | Signs the phone's relay requests, token writes and self-retire. Its public key is pinned by the desktop and registered with the relay. |
| Desktop key-agreement key, X25519 | Desktop, at pair creation | The life of the pair | HPKE recipient static key. Its fingerprint is in the QR. Rotated only by re-pairing. |
| Phone key-agreement key, X25519 | Phone, per pairing attempt | One pairing attempt | HPKE sender key. Never reused across pairings. |
| Publisher content key, 32 bytes | Both sides, derived per epoch by HKDF-SHA256 from the HPKE export (§3 below) | The life of the epoch | Seals envelopes the phone opens. |
| Receiver control key, 32 bytes | Both sides, derived per epoch by HKDF-SHA256 from the HPKE export (§3 below) | The life of the epoch | Seals the phone's own small control objects. |

Key separation is by purpose, by lifetime and by signer. The signing keys never
encrypt, the content keys never sign, and the pairing secret never outlives the
ceremony. Editing the document later must not merge them.

The epoch keys are derived per epoch, not once for the pair:
`content_key(n) = HKDF-SHA256(export, info = "spaceport-push/v1/content" || epoch_be)`
and `control_key(n) = HKDF-SHA256(export, info = "spaceport-push/v1/control" || epoch_be)`,
where `epoch_be` is the epoch number as a big-endian `u64`. Both labels are
distinct from the pairing and confirmation labels in §5, so an epoch key is
never also a pairing key.

`pair_id` is 16 random bytes chosen by the desktop. It names the pair on the
relay and in every envelope. It is not a secret, but the relay only ever sees
it as a pseudonym.

Fingerprints are SHA-256 over the raw 32-byte public key, written as 64 lowercase
hex characters. The QR carries one fingerprint per desktop key, so a swapped key
is visible to a human reading the pair screen as well as to the phone.

## 4. QR pairing transcript

The QR payload is versioned JSON, UTF-8, at most 512 bytes:

```json
{
  "v": 1,
  "pair_id": "<32 lowercase hex>",
  "relay_origin": "https://relay.example.invalid",
  "expires_at": 1797552000,
  "secret": "<64 lowercase hex, 32 bytes>",
  "desktop_signing_fp": "<64 lowercase hex>",
  "desktop_agreement_fp": "<64 lowercase hex>"
}
```

`secret` and the fingerprints are shown here as placeholders. No real credential
belongs in this repository or in any evidence file.

The desktop shows the code as a QR image plus the two fingerprints as grouped
hex, and states the expiry. The phone refuses a code whose `v` it does not know,
whose `expires_at` is not in the future, whose `relay_origin` is not https, or
whose fingerprints it cannot read. The desktop refuses a registration naming a
different `relay_origin` than the one it printed.

`expires_at` is five minutes after the code appears. A code is single-use:
`pair_id` is retired on success, on refusal and on expiry.

When it shows the code, the desktop publishes `pair_id`, its two public keys
and the expiry to the relay, so the relay can serve them at
`GET /v1/pair/<pair_id>` and refuse a code past its expiry.

The relay publishes the two desktop public keys at `GET /v1/pair/<pair_id>`,
unauthenticated, because `pair_id` is the pseudonym the phone already holds.
The phone fetches both keys, hashes each raw 32-byte key with SHA-256 and
compares the results against both QR fingerprints, `desktop_signing_fp` and
`desktop_agreement_fp`, **before** it runs HPKE Seal or sends any
secret-derived material. A mismatch is V5's refusal. The desktop signing key
that signs `control.epoch` and the confirmation is the key whose fingerprint
the phone scanned, so the same check pins both keys.

## 5. Receiver registration and key confirmation

The relay is not trusted during pairing, so the registration is
MAC-verified and both key confirmations are checked.

1. The phone generates its signing key and its per-attempt agreement key, and
   keeps both until the pair succeeds or fails.
2. The phone fetches both desktop public keys from `GET /v1/pair/<pair_id>` and
   checks both SHA-256 fingerprints against the QR as §4 requires; any mismatch
   is V5's refusal and no secret-derived material is sent. Only then does it run
   HPKE Seal in psk mode to the desktop's agreement key. The pre-shared key is
   the 32-byte QR secret, and `pair_id` plus `relay_origin` plus `expires_at`
   are bound into the key schedule as info.
3. The phone sends `POST /v1/pair` with `pair_id`, `phone_signing_pub`,
   `phone_agreement_pub`, the HPKE encapsulation, `encrypted_payload`, and
   `mac = HMAC-SHA256(secret, "spaceport-push/v1/register" || pair_id ||
   relay_origin || expires_at || phone_signing_fp || phone_agreement_fp)`.
4. The relay stores the attempt and forwards it. It cannot compute the MAC, so
   it cannot substitute either phone key. A substitution makes the MAC fail at
   the desktop, and the desktop aborts the pair.
5. The desktop checks the MAC, the expiry, its own fingerprints and that
   `pair_id` is still live. It opens the HPKE payload, which yields the export.
6. The desktop answers with `confirmation = HMAC-SHA256(secret,
   "spaceport-push/v1/confirm" || transcript_hash || desktop_signing_fp)` and its
   agreement public key, so the phone can compare the key it used against the
   fingerprint it scanned. `desktop_signing_fp` is the fingerprint of the
   desktop signing key the phone scanned, and that key signs `control.epoch`
   and later desktop requests. `transcript_hash` is SHA-256 over the canonical
   QR fields in §4 followed by the two phone public keys, so neither side can
   renegotiate a field after the fact.
7. The phone checks the confirmation and the fingerprint. Both sides derive the
   publisher and receiver keys from the HPKE export with HKDF-SHA256, under
   the epoch labels in §3.
8. The desktop keeps the pair pending and writes its pair record to
   platform-protected storage; the phone writes its record to the Keychain.
   Both sides delete the pairing secret.
9. The phone signs `transcript_hash` as an ACK, or sends its first signed relay
   request. The desktop marks the pair active only after that phone-signed ACK
   or first signed request. The desktop then registers the phone's signing
   public key with the relay in a desktop-signed request, and the relay
   authorises that key only for this pending-to-active transition. From here on
   the relay authorises against signatures, not against the pairing secret.

A failed step at either side aborts the whole pair and deletes every key
generated for it. The relay is told to drop the attempt. There is no partial
pair and no resumed attempt: the user scans a new code. A confirmation lost on
the way back leaves an orphan pending pair at the desktop; it never becomes
active, and a later registration for the same `pair_id` is refused because the
`pair_id` is retired on any outcome (§4, §8, V20).

### Canonical encodings

The registration MAC, the confirmation and `transcript_hash` in this section,
and the signed relay requests in §7, all use one canonical serialisation:

- integers are fixed-width big-endian;
- public keys are raw 32 bytes; a fingerprint is the SHA-256 hash of the raw
  key. The QR in §4 carries fingerprints as 64-character lowercase hex, and
  `transcript_hash` hashes the decoded raw 32-byte fingerprint wherever a
  fingerprint appears in a canonical input;
- strings are length-prefixed with a `u16` big-endian length, or otherwise
  self-delimiting;
- `relay_origin` is canonical: lowercase scheme and host, default port omitted,
  no trailing slash, and both sides reject a non-canonical origin;
- `method` is uppercase;
- `path` is the raw path and query exactly as sent;
- each context carries its own distinct label (`spaceport-push/v1/register`,
  `spaceport-push/v1/confirm` and `spaceport-push/v1/request`), so a value
  signed or MACed for one context cannot be presented in another.

The `POST /v1/pair` shape is the implementation design of #593, not a frozen
contract. The MAC input list above is the part that must not change silently,
because changing it changes what the relay could substitute.

## 6. Envelopes and freshness

Every encrypted object carries these fields as AEAD associated data. The
associated data is canonical: fields in this order, each encoded as named here,
no optional members.

```
"spaceport-push/v1" || 0x00
|| schema_version    u8
|| pair_id           16 bytes
|| stream            u8     (1 = snapshot, 2 = alert, 3 = live activity, 4 = control)
|| epoch             u64 big-endian
|| seq               u64 big-endian
|| created_at        u64 big-endian seconds
|| expires_at        u64 big-endian seconds
|| content_type      u8
```

The AEAD is XChaCha20-Poly1305 with a 24-byte random nonce stored beside the
ciphertext. Plaintext is a versioned, bounded document, at most 16 KiB; the
schema version appears both in the associated data and inside the plaintext, and
a mismatch is a refusal.

`epoch` starts at 1 for a pair. The desktop advances it on a key change or a
re-pair. `seq` starts at 1 in each epoch and increases by one per sealed object
on each stream.

The phone keeps, per pair and per stream, the highest `epoch` and the highest
`seq` it has accepted. It refuses an object when:

- `epoch` is below its stored epoch, or
- `epoch` equals its stored epoch and `seq` is at or below its stored sequence, or
- `epoch` is above its stored epoch by more than one, or
- `expires_at` is in the past beyond a bounded skew (proposed 300 s, owned with
  §13.4), or `created_at` is in the future beyond that skew (V18), or
- the object does not authenticate under its epoch's key.

An epoch advance is accepted only when a `control.epoch` object is sealed under
the current accepted epoch's control key (not the new epoch's key, which the
phone cannot open yet), is signed by the pinned desktop signing key, and names
the new epoch and the new fingerprints. It is accepted only when the epoch it
names is exactly `stored + 1`; naming the stored epoch or a non-adjacent epoch
is a refusal, and the stored epoch does not change (V19). A bare higher epoch in
an envelope is a refusal. This is what stops a relay from inventing an epoch to
reset a sequence floor.

A refused object changes no stored value and produces no user-visible content. It
is counted for diagnostics as "stale or unauthenticated" without the pair name.

## 7. Relay credentials, token custody and rotation

There are no bearer tokens on this path. Every relay request from either device
is signed with that device's Ed25519 key over:

```
"spaceport-push/v1/request" || pair_id || relay_origin || method || path || sha256(body) || issued_at u64 seconds || counter u64
```

where every field uses the canonical serialisation of §5, so the signature
covers the canonical `relay_origin` as well as the method, path, body hash,
time and counter (V21).

The relay stores the signer public keys
registered at pairing, the highest counter per signer, and rejects any request
whose counter is not greater than the stored one, or whose `issued_at` is more
than 300 seconds away from the relay's clock. Clock skew inside that window is
harmless, because the counter carries replay protection.

The Spaceport desktop is the credential authority. It issues the pair record, it
authorises the phone's signing key at the relay, and it revokes both. The relay
enforces what the desktop signed. The relay cannot mint, extend or transfer a
credential, and it cannot add a second phone to a pair.

APNs device tokens are the phone's, not the desktop's. The phone writes them
under its own signature, bound to `pair_id` and `installation_id`. The relay
rejects a token write from one pair for another pair's installation, and rejects
a desktop request that names a token. Rotation replaces the previous token and
keeps at most two per installation so that an in-flight push is not lost.

The relay accepts no arbitrary APNs topic and no arbitrary payload. The provider
signing key lives only in the provider service. The desktop never holds an APNs
credential, and `mobile/apple` keeps its separate entitlement story under #594.

## 8. Revocation and device loss

Revocation is a signed, timestamped request, not a token reset. The desktop
signs `pair.revoke` and the phone signs `pair.retire`. The desktop must show a
confirmation before it revokes.

What the desktop's revocation does:

1. The desktop signs `pair.revoke` for `pair_id` with its signing key, naming a
   reason class and a fresh counter.
2. The relay verifies the signature, records a tombstone for `pair_id`, deletes
   the stored snapshot and the device tokens, and refuses later events for that
   pair with an explicit reason.
3. The phone receives the tombstone on its next request, deletes its pair record
   and stops decrypting. Until then it still refuses replays through its stored
   epoch and sequence floor, and the relay refuses new events because the pair is
   tombstoned.
4. The desktop deletes its pair record from platform-protected storage.

What a phone-initiated revoke does: the phone signs `pair.retire`, the relay
tombstones the pair and drops the tokens, and the desktop drops its record when
it next signs a request and is told the pair is gone. A phone that is lost or
stolen cannot sign anything, so the desktop's revocation is the one that
matters.

Tombstones are kept for at least the snapshot TTL so a straggler push cannot be
re-stored. Losing a tombstone costs future delivery only: the phone's stored
epoch and sequence floor still refuse any object it has already accepted, and
`expires_at` refuses older objects once their time has passed (V15, V16, V18).

Reinstall and re-pair follow the same rules. A reinstall destroys the Keychain
items, so the phone holds no floor and no pinned key; the user pairs again with
a new `pair_id`. The old pair must be revoked at the desktop, which is a step the
UI has to name rather than assume.

The honest limit, stated here because the UI has to state it too: no-account
end-to-end encryption cannot recover past confidentiality. A stolen, unlocked
phone already holds the most recent snapshot and the keys that open it, and a
stolen phone that is unlocked at the wrong moment can take one more snapshot.
Revocation stops future deliveries only. The bounds that limit the damage are
the snapshot TTL, the 16 KiB cap, "retain the latest snapshot only, keep no
notification history", and the OS-level device lock. No key-ratchet or
forward-secret scheme is proposed for v1, because none of the three decisions
requires one and inventing one here would be exactly the work D76 gates.

## 9. Desktop secret storage

The desktop stores one record per pair: its signing key, its agreement key, the
phone's two public keys and fingerprints, the derived content keys for the
current epoch, and the counters it has issued.

The phone stores one record per pair too: the pinned desktop signing and
agreement public keys with their SHA-256 fingerprints, the current epoch's
content and control keys, the per-stream `(epoch, seq)` floors, its own request
counter, and its `installation_id`. The phone writes that record atomically in
its Keychain item. A reinstall that loses the record, including the request
counter and the floors, is covered by pairing again with a new `pair_id`, as §8
says; the old pair is revoked at the desktop.

| Target | Store | Named detail | Refusal instead of fallback |
| --- | --- | --- | --- |
| macOS | Data Protection Keychain, generic password item | service `ai.2389.spaceport.push`, account `pair:<pair_id>`, `kSecUseDataProtectionKeychain` with `kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly`, added through Security.framework `SecItemAdd`/`SecItemCopyMatching` and readable only through the app's own (app-only) Keychain access group | A locked or unavailable keychain disables publishing. The client does not write the key to disk. |
| Windows | Credential Manager, `CRED_TYPE_GENERIC` | target `Spaceport/Push/<pair_id>`, user scope, `CRED_PERSIST_LOCAL_MACHINE` so the item survives logon sessions and still never roams | `CredentialBlob` is capped at 2560 bytes; a record that does not fit moves as one blob under DPAPI (`CryptProtectData`, user scope, `CRYPTPROTECT_LOCAL_MACHINE` unset) in the per-user app state directory. No plaintext file either way. |
| Linux | Secret Service, `org.freedesktop.secrets` | collection `login`, attributes `application=spaceport`, `purpose=push-pair`, `pair=<pair_id>`, via `oo7` 0.6, which the workspace already depends on for the Linux notification bus | No reachable Secret Service provider means pairing is refused with an explicit error. A headless session does not get a weaker store. |

The macOS model is the Data Protection Keychain only. `kSecUseDataProtectionKeychain`
requires a signed app with the `application-identifier` and
`keychain-access-groups` entitlements. The legacy file-based Login Keychain item
cannot take the data-protection accessibility attribute, so it is not a
fallback; a build that cannot carry those entitlements refuses pairing instead
of writing a weaker item. The phone side follows the same choice: its app and
its extensions share a Keychain access group for the pair record, which is the
access-group question §13.7 records.

Rules that hold on every target:

- Keys enter memory only through these stores, are held in zeroizing buffers,
  and are dropped as soon as the request that needed them is done.
- Keys never enter the state file, the settings file, a log line, a diagnostics
  export, a panic report or a command line argument.
- The stored items are device-local. A backup restored onto a second machine
  must not yield a working pair, which `ThisDeviceOnly` and the user-scope
  stores give on macOS and Windows; on Linux the Secret Service item inherits
  the login keyring's own policy and the client states that it does not control
  it.
- Unpairing deletes the item, and a delete that fails is reported, not ignored.
- The phone side is out of this section's scope but not out of the protocol: its
  pair record, including its signing and agreement keys, lives in the Data
  Protection Keychain. The record's access group is shared with the notification
  service extension and the widget extension so they can read the content key
  (§13.7); the phone signing key stays app-only. Its `kSecAttrAccessible` choice
  is qualified with G-PUSH-ACTIVITY, not here.

### Proof procedure that would close the storage half of the gap

Each run below is a check on a real desktop session, not a unit test of a mock.
All are unrun today.

| Target | Check |
| --- | --- |
| macOS | Pair a disposable fixture client that stands in for the phone. Confirm one keychain item exists for the pair, that no file under the app state directory contains the key bytes, and that `security find-generic-password` from another login user fails. Unpair, and confirm the item is gone. Lock the keychain and confirm publishing stops with an explicit state rather than a plaintext write. |
| Windows | The same four checks with `cmdkey /list` and a second local user, plus a record large enough to need the DPAPI path, to prove the fallback is not a plaintext file. |
| Linux | The same four checks against `secret-tool`, both on a graphical session with a provider and on a session where the provider is stopped, to prove the refusal. |

Two of the three targets are not on the machine that drafted this file. That is
a scheduling constraint for #593, not a protocol question.

## 10. Metadata exposure

| Party | Learns | Must not learn |
| --- | --- | --- |
| Relay, storing a pair | `pair_id`, both public keys, ciphertext sizes, request times, source IPs, push type and topic, device tokens | Plaintext, keys, host names, agent names, terminals, counts, notification bodies, snapshot contents |
| Relay, during pairing | `pair_id`, both desktop public keys (published when the code is shown), `relay_origin`, expiry, the two phone public keys, the HPKE encapsulation, the MAC | The pairing secret, the phone's private keys, anything about the user |
| APNs and Apple | Device token, topic, push type, payload size, delivery time, and whatever plaintext the payload holds — in strict mode, generic text only | Anything the envelope protects; but a single generic payload is still a beacon that a phone is being poked |
| Network observers | TLS endpoints and timing | Ciphertext contents; pairing traffic is TLS as well as end-to-end |
| Spaceport desktop | Everything it publishes; nothing it does not choose to publish | — |

Timing and size are not hidden. Padding every envelope to the 16 KiB cap would
hide size, and batching would hide timing, but both leave a fingerprint of a
different shape. v1 accepts the leak and says so; #596 owns the bounds.

## 11. Negative test vectors

Each row is a case the path must refuse or contain, and each row is unrun. The
"observable" column names what a test can assert without reading user data.

| # | Attempt | Expected refusal | Observable |
| --- | --- | --- | --- |
| V1 | Scan a code whose `expires_at` has passed | Desktop refuses at `/v1/pair`; relay drops the attempt | No pair record on either side |
| V2 | Register a second phone for an already completed `pair_id` | Relay answers `409`; desktop refuses even when asked directly | The first pair keeps working unchanged |
| V3 | Flip one byte of the registration MAC | Desktop aborts the pair | Pair record count unchanged |
| V4 | Relay swaps the phone agreement key before forwarding | Confirmation fails at the phone; MAC fails at the desktop | Neither side stores a pair |
| V5 | Relay serves a desktop agreement key that does not match the QR fingerprint | Phone refuses before sending any secret-derived material | No request with the secret leaves the phone |
| V6 | Read a snapshot with another pair's credential | Relay answers `403`; the AD `pair_id` would also fail authentication | No plaintext, no state change |
| V7 | Write a device token that belongs to another pair's installation | Relay answers `403` | The other pair's token list is unchanged |
| V8 | Replay a snapshot with a lower `seq` | Phone refuses | Stored floor unchanged; screen shows the prior state |
| V9 | Replay a snapshot with the same `seq` and different ciphertext | Phone refuses | Same as V8 |
| V10 | Serve a higher `epoch` with a reset `seq` and no signed `control.epoch` | Phone refuses | Stored epoch unchanged |
| V11 | Replay a pre-revocation request after a revoke | Relay refuses on the counter | No events accepted for the tombstoned pair |
| V12 | Send a request with a `counter` at or below the stored one | Relay refuses | No state change |
| V13 | Send a request whose `issued_at` is 10 minutes off the relay clock | Relay refuses | No state change |
| V14 | Sign a request with a key that is not the registered one | Relay refuses | No state change |
| V15 | Deliver after the desktop revoked the pair | Relay refuses because the pair is tombstoned | No push reaches the device; the phone refuses anything it already accepted by its stored floor, and anything older by expiry |
| V16 | Serve an old snapshot after a relay lost its tombstone | Phone refuses on `expires_at` beyond the skew, or on the epoch and sequence floor for a non-expired object | Stored floor unchanged; expired objects refused by expiry, not by the floor |
| V17 | Emit a Live Activity or alert with a destination that no longer exists | Navigation falls back to the agent list; no execution attempted | Existing boot-fence behaviour in `crates/spaceport-live/src/notifications.rs` is the reference |
| V18 | Serve an expired envelope within the epoch with a `seq` above the stored floor | Phone refuses on `expires_at` beyond the skew window | Stored floor unchanged; no content shown |
| V19 | Replay a stale `control.epoch` naming the stored epoch or a non-adjacent epoch | Phone refuses; stored epoch does not change | Stored epoch unchanged |
| V20 | Replay a registration for a `pair_id` after the pair completed | Desktop refuses; `pair_id` is retired | The active pair keeps working unchanged |
| V21 | Present a request signed for `relay_origin` A at origin B | Relay refuses; the signature covers the canonical origin | No state change |

V1–V16 and V18–V21 are the G-PUSH-CRYPTO vectors. V17 belongs to A59's
navigation half and is listed so the reader does not assume push navigation
reuses the toast path without checking the boot fence.

## 12. Where the publisher reads its facts

Nothing new is invented for the payload. The publisher consumes validated state
and semantic notices that already exist: `crates/spaceport-live/src/notifications.rs`
produces bounded notices and resolves their target through the boot fence,
`crates/spaceport-gpui/src/notifications.rs` holds the evidence, delay, mute and
focus policy, and SP-013's rule that stale content is never presented as live
carries over unchanged. The projection, its bounds and the subscriber live in
#595 and #599; this document only insists that an envelope's `created_at` and
`expires_at` describe the observation, so a delivered snapshot can be marked
stale honestly.

## 13. Unresolved decisions

Each one needs a decision before implementation, and none is decided here. The
verdicts recorded below are the D76 reviewer's, not operator rulings; an item
stays open until the owner assigns it.

1. **Reviewer (D76).** The owner names the reviewer; this sketch is not approved
   until then. The review should cover §5 (what the relay could substitute),
   §6 (freshness), §8 (revocation semantics and the honest limit) and §9
   (per-platform storage). The author of epic #337 is a natural
   first reader; a second reviewer with a cryptographic or an Apple-platform
   background would cover what one reader tends to miss.
   **Reviewer's verdict:** accepted; the independent review is recorded with
   this sketch (`douglas.r.sutton`). The reviewer recommends a second reader
   with an Apple-platform background for §9 and §13.7, where one reader is most
   likely to miss a platform fact. That second reader is not assigned, so the
   item stays open for the owner.
2. **Primitive set and crates.** HPKE (RFC 9180) psk mode with
   X25519/HKDF-SHA256/ChaCha20Poly1305, Ed25519 signatures, HMAC-SHA256 and
   XChaCha20-Poly1305 envelopes are proposed. None of those crates
   (`hpke`, `ed25519-dalek`, `chacha20poly1305`) is in `Cargo.lock` today;
   `sha2` and `zeroize` already are. Adding three crypto crates is a dependency
   decision with audit and `cargo-deny` consequences, and it belongs to the
   review.
   **Reviewer's verdict:** agreed, with the clarification that `hpke`,
   `ed25519-dalek` and `chacha20poly1305` are RustCrypto crates, `cargo-deny`
   licences and advisories must be checked, exact versions pinned, and no extra
   crate added beyond those named. The dependency decision still belongs to
   the owner, so the item stays open.
3. **What the relay must hold.** Signature verification requires the relay to
   store both public keys, which makes a stable per-pair pseudonym visible to
   it. The alternative — a shared symmetric key at the relay — would let the
   relay forge requests. This sketch chooses signatures and accepts the
   pseudonym; confirm that trade.
   **Reviewer's verdict:** accepted; a shared symmetric key at the relay would
   let it forge requests and is strictly worse. The trade stays open for the
   owner to confirm.
4. **Skew window and request lifetime.** 300 seconds is proposed for
   `issued_at`, and the same 300 seconds is proposed for the object-expiry skew
   in §6. A desktop whose clock jumps forward would be refused until it
   catches up; a monotonic counter does not fix a wall-clock jump in the other
   direction.
   **Reviewer's verdict:** accepted with the added clarification that 300
   seconds is freshness only and the monotonic counter is the replay
   protection, so counters must be persisted before a request is sent. The
   reviewer adds that the relay should return its clock in the refusal body
   (unauthenticated is fine), so a skewed client can say "your clock is off"
   instead of failing silently. Both stay open for the owner.
5. **Snapshot TTL and size.** 24 hours and 16 KiB are proposed. #596 owns the
   final bound.
   **Reviewer's verdict:** accepted as proposals, #596 owns the final bounds,
   conditional on the phone enforcing `expires_at` (§6, P1-3). Open for the
   owner and #596.
6. **Epoch authority.** Only the desktop advances the epoch, and only with a
   `control.epoch` object sealed under the current epoch's key and signed by
   the pinned desktop signing key (§6). Whether the phone may force an advance
   after a suspected relay rollback is open.
   **Reviewer's verdict:** accepted that only the desktop advances the epoch;
   the phone should not force an advance. Its remedy for a suspected rollback
   is refusing the object and surfacing a re-pair, and no phone-initiated epoch
   exists in v1. Open for the owner to confirm.
7. **Widget and extension keys.** Whether the notification service extension and
   the widget extension get the same pair key or their own is a G-PUSH-ACTIVITY
   question with a storage consequence on the desktop side, so it stays open
   here.
   **Reviewer's verdict:** agreed that it stays open; the extensions need to
   decrypt received payloads, so they read the same pair record's content key
   through the shared Keychain access group, while the phone signing key stays
   app-only because extensions do not sign relay requests in v1. Final wording
   stays with G-PUSH-ACTIVITY, and the access group follows from the Data
   Protection Keychain choice in §9.
8. **Windows storage API.** Credential Manager first with DPAPI for oversized
   records is proposed. The reverse order is defensible and simpler to test.
   **Reviewer's verdict:** prefers DPAPI first — one user-scope DPAPI blob in
   the per-user app state directory is a single code path, avoids the
   2560-byte split and is simpler to prove, with no plaintext file either way.
   Credential Manager first with a DPAPI fallback is acceptable if the split is
   tested; the §9 proof already asks for an oversized record. Open for the
   owner.
9. **Headless or provider-less Linux.** This sketch refuses pairing. Whether a
   desktop user with no Secret Service provider is better served by a refusal or
   by a passphrase-protected file is a product decision, not a crypto one.
   **Reviewer's verdict:** refuse pairing; no weaker store. A
   passphrase-protected file is a separate product option, not the default of
   this protocol. Open for the owner.
10. **Multi-publisher.** SP-027 fixes one publisher per phone. Multi-publisher
    ownership is out of v1 and should not be designed here.
    **Reviewer's verdict:** agreed; out of v1, one publisher per phone. Open for
    the owner to close.
11. **APNs credentials and relay deployment.** Both stay gated: #594 proves
    transport, and no provider key, topic or deployment is created by this
    document. The relay is a Worker plus a Durable Object that must remain
    forkable, and its self-hosting story is #601's.
    **Reviewer's verdict:** agreed; both stay gated (#594, #601), nothing here
    creates a credential, topic or deployment, and the Worker plus Durable
    Object stays forkable. Open for the owner.
12. **`relay_origin` pinning.** The desktop refuses a registration naming a
    different origin. Should the phone also refuse a TLS certificate change or a
    redirect at that origin? Proposed: refuse redirects, do not pin certificates.
    **Reviewer's verdict:** agreed; the phone refuses redirects at that origin
    and does not pin certificates. The reviewer also requires the exact
    canonical origin in every signed transcript and request (P1-4). Open for
    the owner to confirm.
13. **CLI surface.** AGENTS.md requires a `spaceport` command when a feature adds
    something an agent could ask the running app for, so `spaceport push status`,
    `spaceport push pairs` and `spaceport push revoke` arrive with #593, not
    here. Their shapes are not designed yet.
    **Reviewer's verdict:** agreed that the three commands arrive with #593,
    and suggests `spaceport push status [--json]`, `spaceport push pairs
    [--json]` and `spaceport push revoke <pair-id>` with an explicit
    confirmation step — the desktop must show a confirmation before revoking
    (§8), and the CLI must not bypass it with a bare flag. Shapes stay open
    until #593.

## 14. What this record does not prove

- No implementation, no crate, no relay, no Worker, no client change.
- No APNs credential, topic, certificate or provider key.
- No vector executed, no storage check run, no leg recorded.
- The D76 review approved this sketch with seven required clarifications,
  which are folded in here; the review did not see the fold and did not run
  code, vectors or proofs. The §13 decisions remain open until the owner
  assigns them.

G-PUSH-CRYPTO closes when the vectors run against an implementation behind #593
and #596 and the §9 proof procedure has run on macOS, Windows and Linux. Until
then it stays `open` and T13 stays `blocked`.
