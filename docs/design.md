---
title: Design decisions
nav_order: 4
---

# Design decisions

What an implementation must do is in the [specification](https://librotenado.dev/spec/); why librotenado exists is in the
[whitepaper](https://github.com/librotenado/whitepaper). This page keeps the reasons for the decisions between the two.

## One model, and formats as translations of it

Formats, countries and products are described in relation to the model, never the other way round. If a country
distinguishes something the model does not, the model is extended for everyone; the distinction is not hidden in a mapping
for that country.

| Family | Examples | Role |
|---|---|---|
| European e-invoice | EN 16931 (UBL, CII), Peppol BIS Billing 3.0 | invoices in and out |
| National e-invoicing and reporting | SdI (Italy), KSeF (Poland), VERI\*FACTU (Spain), the French system, XRechnung and ZUGFeRD (Germany) | invoices, clearance and reporting data |
| Audit files | SAF-T and its national variants, the German data transfer (Z3) | export of the books for authorities and auditors |
| Bank statements | ISO 20022 camt.053, SWIFT MT940, the CSV files of banks | entries of the bank as receipts, matched to open items |
| Financial statements | XBRL, Inline XBRL (ESEF), E-Bilanz | export of reports |
| Charts of accounts | PCG (France), SKR 03 and SKR 04 (Germany) | views on the harmonised chart |

This is the scope, not the state. Which of them are implemented is in the
[specification's overview](https://librotenado.dev/spec/), what is missing in [what is planned](roadmap.md).

## What a translation has to state

- the exact version of the format it implements;
- for every element of the format, the element of the model it maps to;
- what is lost, if anything, in each direction;
- the test cases that show it.

The same input always gives the same output. Where the format can hold everything, importing what was exported gives back
the data of the model. Where it cannot, the specification names the difference, and nothing is invented on the way back.
Official examples of authorities and standards bodies are used as test cases wherever their licences allow.

## Events, clocks and chains

- **Immutable events** ([0002](https://librotenado.dev/spec/0002-events.html)), because copies that only grow can be merged
  by union, without a server that decides, and because bookkeeping corrects by reversal anyway.
- **Hybrid logical clocks**, because the devices need an order that respects what each knew when it wrote, and that
  still stays close to the time on the wall ([Kulkarni et al., technical report,
  2014](https://cse.buffalo.edu/tech-reports/2014-04.pdf)). The date of a booking is separate from it.
- **One chain per device, not one per set of books**, because devices write offline without agreeing with each other. A
  gap or an altered event in a device's chain shows to anyone who holds it.
- **The canonical encoding of RFC 8785** ([0003](https://librotenado.dev/spec/0003-canonical-encoding.html)), because a hash
  is of use only if every implementation computes the same one.
- **A review list instead of merge rules**, because a rule that settles two reversals of one booking silently would
  alter the books without anyone having decided it.

## No encryption of its own

Up to version 0.24 the specification had a carrier of its own, with members, keys and relays. It was withdrawn in 0.25:
how a group shares encrypted data is not a question of accounting, and the design used classical cryptography only.
[0006](https://librotenado.dev/spec/0006-encryption.html) says what any carrier has to do instead. One of its demands comes
from accounting: whoever joins reads the books from their beginning, as a new tax adviser or an auditor must. A carrier in
which new members do not get what was written before is not enough.

## Filings through separate adapters

An adapter that submits to an authority is a service of its own behind a small interface
([0007](https://librotenado.dev/spec/0007-filings.html)). So it can use what an implementation cannot contain – ERiC, for
example, is not open source –, can run on the same machine or at a provider, and keeps the credentials out of the books.

## Versions

Specification and library share one version; until 1.0, any version may change what an earlier one specified. The harmonised
chart, the translations and the report mappings have versions of their own, and books name the chart they use. So a national
form can change without touching the books. A closing names the software its figures were derived with, and filings name the
state of the books they came from.

## Governance

librotenado is published by falkOSS and kept apart from any product: its own organisation, repositories, website and
whitepaper, and no rule that assumes a product. It is meant to be able to move as a whole to an independent body, a
foundation or a standards organisation. Which body and by which process is OPEN. Until then decisions are made in public, as
[CONTRIBUTING.md](https://github.com/librotenado/librotenado/blob/main/CONTRIBUTING.md) describes, and every statement about
an existing standard, law or system needs a source.
