# 0006 Encryption

Version 0.25, draft. Requirements on whatever carries books between people and devices; the reference library
implements no carrier.

Books are end-to-end encrypted between the people and devices that share them. How – which algorithms, which list of
members, which relay – is not specific to accounting, and this specification does not lay it down: a set of books is
a set of events (part 0002) and the originals they name (part 0005), and any carrier that meets the requirements below
may move them. Two implementations that share a carrier share books; two that do not exchange a copy – the data
transfer of part 0010.

Versions 0.5 to 0.24 specified a carrier of their own: members, keys, envelopes, relays, invitations and recovery
codes. It is withdrawn. It used classical cryptography only, and it was a second answer to a question that is not
about accounting. Implementations that wrote books under it keep every event as it is: what is withdrawn is the
envelope, not the event.

## What a carrier must do

- **The bytes stay.** An event MUST arrive as the canonical encoding (part 0003) that was written. Its identity is the
  hash of these bytes; a carrier that writes an event anew makes another event, and reversals, closings and links that
  name it no longer find it. Originals likewise arrive byte for byte.
- **One set per books.** The events of a set of books MUST be kept apart from those of others, so that each device
  has one chain per books (part 0002). A carrier may add events of its own under other kinds: a reader keeps and
  hashes them like every kind it does not know.
- **No order needed.** Events may arrive late, repeatedly and in any order.
- **End to end.** Events and originals MUST be encrypted between the members' devices. Whoever relays or stores them on
  the way MUST NOT be able to read them, nor to add a member unnoticed.
- **Post-quantum.** Books are kept for a decade and more. Keys SHOULD be agreed in a way that also withstands quantum
  computers, combined with a classical one.
- **The writer is known.** A member who receives an event MUST be able to check which member sent it, and that this
  member may write under the event's device name (part 0002).
- **History for new members.** Whoever is added reads the books from their beginning: books are of use as a whole.
- **Removal.** After a member is removed, what is written later MUST be closed to it.
- **Recovery.** People MUST be able to get their books back after losing every device, with something they keep apart
  from them.

## What an implementation should do

- **Rights.** Distinguish members who manage, who write and who only read. A set of books that a member may only read
  refuses its bookings before they are written.
- **Access for a time.** An auditor or adviser is often given access up to a day. After it, the member SHOULD be served
  nothing more and be removed. Access narrower than the whole history – one financial year – is not a membership but
  a copy of the period (part 0010).
- **Servers in sight.** A backend that processes books in plain text – recognition, scheduled bank retrieval, filings –
  is a member like any device, and SHOULD be visible as such to the people whose books it reads.
- **Keys.** Keep a device's keys in the key store of the operating system rather than in a file beside the books, and
  keep the books on the device encrypted.

## Limits

These hold for every carrier, and implementations SHOULD state them:

- **Removing a member protects the future, not the past.** What a member has read, it may have kept.
- **Losing every key of the books loses the books.** There is no master key but what recovery uses.
- **A relay sees** which books it holds, who sends when and roughly how much.
