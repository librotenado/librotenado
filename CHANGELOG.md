# Changelog

Specification and library share one version. Until 1.0, any version may change what an earlier one specified. The format
follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

## [0.30.0] – 2027-01-02

On kernoid 0.14. Nothing changes in the bytes and hashes of events, nor in what the library computes.

- Library: `kernoid-core`, `kernoid-codec` and `kernoid-markup` 0.14.1. What `librotenado` hands on from `kernoid-core` keeps its
  path and is as before, but to Rust it is another type than that of 0.13: a program that names kernoid's crates itself
  raises them together with this version.
- Specification, 0002: events dated more than 24 hours ahead, where what carries the events keeps them apart. They count; no
  clock follows them; no period is closed until their time has come.

## [0.29.0] – 2027-01-01

The rules of 2027. Whoever keeps German books for 2027 updates. Nothing changes in the bytes and hashes of events.

- New: the German VAT returns (Voranmeldung and annual return) and the wage tax return of 2027, with the Kennzahlen of
  2026: `ReportMapping::de_ustva_2027`, `de_ust_2027`, `de_lsta_2027`.
- New: payslips of 2027 with the contribution ceilings, rates and limits of that year, each with its source in
  `spec/data/law/de.json`. The BMF has not published the Programmablaufplan of 2027, so wage tax is computed by that of
  2026, as it has employers do; `payroll::wage_tax_is_provisional` says so. It is as a rule to be corrected later.
- **Not yet for 2027**: payslips of minor and short-term employments (the levies U1 and U2 of the Minijob-Zentrale are
  missing), income tax (no tariff is enacted), and the Anlage EÜR (no form is published).
- Changed: a value published anew for every year counts only for its year. Where one is missing, `payslip_figures`
  returns the new `PayrollError::Values`, which names it, and never takes that of the year before.
- Changed: `PayrollError` is `#[non_exhaustive]`. A program that matches every variant adds an arm for the others; further
  reasons no longer break it.
- Fixed: trade tax from 2027 took a multiplier below 280 %, the least since then (§ 16 Abs. 4 GewStG). It is refused now;
  `minimum_multiplier` gives the least of a year.
- Fixed: line 3 of the wage tax certificate left out compensation, which the forms of 2025, 2026 and 2027 count in it and
  name again in line 10. Certificates of employees with a compensation are to be computed anew.
- New: line 16c of the wage tax certificate from 2027, the wages free of tax as Aktivrente.
- From 1 October on, a daily check fails while the rules of the year to come are missing and not entered as awaited.

## [0.28.0] – 2026-12-31

On kernoid 0.13. Nothing changes in the specification, nor in the bytes and hashes of events.

- Library: `kernoid-core`, `kernoid-codec` and `kernoid-markup` 0.13.2, whose code is that of 0.12. What `librotenado` hands
  on from `kernoid-core` keeps its path and is as before, but to Rust it is another type than that of 0.12: a program that
  names kernoid's crates itself raises them together with this version.
- Documentation: [Design decisions](https://librotenado.dev/design.html) and
  [What is planned](https://librotenado.dev/roadmap.html), taken over from the whitepaper and brought up to date.

## [0.27.1] – 2026-12-28

Security: whoever reads invoices from others with the library updates. Nothing changes in the specification.

- Fixed: `en16931::read_pdf` (feature `pdf`) unpacked what is in a PDF without limits, so that a small file made for it
  could take all memory and end the program that read it. All versions since 0.2.0 are affected. The attached files are now
  found without unpacking anything else, each may have at most 16 MiB and those looked at 64 MiB together.
- An encrypted PDF is no longer read, not even one without a password. PDF/A-3, which ZUGFeRD and Factur-X prescribe,
  allows no encryption.
- Fixed: `en16931::read` refuses XML with more than two million tags. An invoice of ten thousand lines has about a million.

## [0.27.0] – 2026-12-28

On kernoid 0.12, and XML read with its reader. Nothing changes in the specification, nor in the bytes and hashes of events.

- Fixed: an invoice with lines nested thousands deep ended the program that read it, for want of stack. XML nested deeper
  than 64 elements is now refused.
- Fixed: the text of an element in an invoice or a statement was read only up to the first comment or processing
  instruction in it, so that `<Amount>1<!-- -->00</Amount>` gave 1. It is read whole now: 100.
- Library: XML is read with `kernoid-markup` instead of `roxmltree`, and invoices and statements are read as before but
  for what is fixed above. New are limits – an element with more than 256 attributes or a name longer than 1024 bytes is
  refused – and the wording in `TranslationError::Xml` and `ReadError::Encoding`.
- Library: `serde` 1.0.230, as 1.0.229 was yanked.
- Library: `kernoid-core`, `kernoid-codec` and `kernoid-markup` 0.12. What `librotenado` hands on from `kernoid-core` keeps
  its path and is as before, but to Rust it is another type than that of 0.11: a program that names kernoid's crates itself
  raises them together with this version.
- Documentation: the calculators name the licences of what is in them.

## [0.26.0] – 2026-12-26

On kernoid 0.11: its crate `kernoid-base` is now `kernoid-core`. Nothing changes in the specification, nor in the bytes
and hashes of events.

- Library: what it hands on from kernoid keeps its path in `librotenado` and comes from the renamed crate. To Rust these
  are other types than those of `kernoid-base`: a program that names kernoid's crates itself changes them together with
  this version.

  | Path in `librotenado` | Up to 0.25.0 | From 0.26.0 |
  |---|---|---|
  | `Bytes`, `CanonicalError`, `MAX_SAFE_INTEGER`, `Object`, `ObjectError`, `Sha256Hash` (also as `ContentHash`), `canonicalize`, `to_canonical_vec`, `to_root` | `kernoid_base::…` | `kernoid_core::…` |
  | `ChainProblem`, `Clock`, `DeviceId`, `EventHash`, `Hlc` | `kernoid_base::log::…` | `kernoid_core::log::…` |
  | – (the error of an invalid device name or hash) | `kernoid_base::ParseError` | `kernoid_core::ParseError` |

## [0.25.0] – 2026-12-26

The generic parts come from kernoid.

- [0006 Encryption](spec/0006-encryption.md): the carrier of its own – members, keys, envelopes, relays, invitations,
  recovery codes – is withdrawn. The part now says what any carrier must do. Events do not change, nor do their hashes.
- Library: `MemberKeys`, `BooksKey`, `MemberList`, `Envelope`, `RecoveryCode`, `Invitation` and what belongs to them
  are gone. Canonical JSON, hashes, clocks and chains are those of `kernoid-base`; `EventHash` and `ContentHash` are
  both its `Sha256Hash`. An invalid device name or hash is `kernoid_base::ParseError`.
- Fixed: a timestamp of another device with the counter 4294967295 stopped the clock of whoever received it (a panic
  in debug builds, in release builds timestamps before those already seen). The clock now goes on in the next
  millisecond.
- Stricter: an event with `seq` 0, with unknown members in `time` or with a kind outside `a-z`, `0-9` and `_` is
  refused.

## [0.24.1] – 2026-12-19

Security updates, nothing changes in the specification.

- lopdf without its default features: chrono, which is unmaintained (RUSTSEC-2026-0543), is no longer a dependency.
- serde_json 1.0.157 (RUSTSEC-2026-0649, -0650, -0659) and curve25519-dalek 5.1.0 (RUSTSEC-2026-0620).

## [0.24.0] – 2026-11-06

The year change.

- [0012 Taxes on profit](spec/0012-taxes-on-profit.md): income tax of 2025 – the tariff, the children's allowances
  and the exemption limit of the solidarity surcharge of 2025, from the Programmablaufplan 2025 of the BMF.
- [0009 Reports](spec/0009-reports.md): values the law sets each year – contribution ceilings, the basic allowance –
  no longer carry into a year they are not published for (`LawValues::of_year`); the limit of minor employment of
  2027 (633 euros, from the minimum wage of 14.60 euros). The Programmablaufplan 2027 and the values of the social
  insurance of 2027 are not yet published.

## [0.23.0] – 2026-11-06

The rulebook.

- The rulebook at librotenado.dev/rules, written from the library when the documentation is built
  (`examples/rulebook.rs`): every account of SKR 03 and SKR 04 with its attributes and its position in each report,
  the tax codes with the fields of the VAT return and the EÜR, and the values of the law.
- [0009 Reports](spec/0009-reports.md): values of the law as data (`spec/data/law/de.json`, `LawValues`) – limits,
  rates, allowances and tariffs of the social insurance, wage tax, income tax, solidarity surcharge, corporation
  tax, trade tax and the interest barrier, each with its provision and the state of its review; the library computes
  with them.
- Calculators in the rulebook – payslip, income tax, corporation and trade tax – running the library compiled to
  WebAssembly (`wasm32-wasip1`) in the browser, by a shim of five WASI functions of our own; the wage tax with every
  value of the Programmablaufplan and the BMF's explanation of it. Review cases (`spec/data/cases/de.json`), tested
  and shown.
- Library: `LawValues`, `LawValue`; `calculator::calculate`; `payroll::wage_tax_steps`, `WageTaxStep`;
  `scripts/pap.py` writes `trace()` with the PAP's explanations.

## [0.22.0] – 2026-11-06

The gaps of German law that need neither ERiC nor a tax adviser.

- [0012 Taxes on profit](spec/0012-taxes-on-profit.md): the interest barrier (§ 4h EStG, § 8a KStG) with interest
  and EBITDA carried forward, its exceptions, and only the deductible interest added for trade tax – attribute
  `interest` `income`; hidden profit distributions and contributions (§ 8 Abs. 3 KStG); tax groups (Organschaft,
  §§ 14 to 19 KStG, § 2 Abs. 2 GewStG). Income tax: children with the allowances, the test against the child benefit
  and surcharges always with them; single parents (§ 24b); extraordinary income by the fifth (§ 34); shares of
  partnerships with their trade tax for § 35; capital income at 25 % (§ 32d).
- [0013 Payroll](spec/0013-payroll.md): pensions paid by the employer (item `pension`, `pension_start`) with the
  allowance for pensions in the PAP and the pensioner's health and care contributions as paying agency; trainees with
  pay up to 325 euros (person group 121); the Aktivrente (§ 3 Nr. 21 EStG, `active_pension`); line 8 of the
  certificate.
- [0009 Reports](spec/0009-reports.md): the capital accounts of partners for the E-Bilanz (Kapitalkontenentwicklung,
  taxonomy 6.10) – `EventSet::capital_accounts`, `capital_account_fields`, attributes `partner`, `liability`,
  `capital`.
- Library: `ProfitTaxFacts` with `hidden_distributions`, `hidden_contributions`, `group` (`GroupRole`),
  `interest_carryforward`, `ebitda_carryforward`, `interest_exception`; `IncomeTaxFacts` with `child_allowances`,
  `child_benefit`, `extraordinary`, `partnership_income`, `partnership_trade`, `capital_income`,
  `single_parent_children`; `PayItemKind::Pension`, `PensionStart`, `GermanTax::active_pension`; `Liability`,
  `CapitalAccount`.

## [0.21.0] – 2026-11-06

Payroll completed; trade tax by the law of 2025; the lines of the income tax forms.

- [0013 Payroll](spec/0013-payroll.md): corrections (`replaces`, Rückrechnung) – in the returns of their period, as
  differences in the Beitragsnachweis of the month paid and in the postings (`Payslip::correction_postings`); the
  Märzklausel (§ 23a Abs. 4, 5 SGB IV) with the values of 2025; short-term employment (person group 110, flat tax of
  25 % with its solidarity surcharge, U1 only above four weeks); minor employment in a private household (5 %, 5 %,
  accident insurance, no insolvency levy); the Lohnsteuerbescheinigung (`EventSet::wage_tax_certificate`, names
  `de-lstb/*`); the church taxes of all communities in the Lohnsteuer-Anmeldung (Kz 41, 63 to 78); the PAP of 2025
  beside that of 2026. The cases of both PAPs were checked against the BMF's interface for programme tests. The
  transmission of Beitragsnachweis and DEÜV needs an approved program (§ 95b SGB IV) – noted.
- [0012 Taxes on profit](spec/0012-taxes-on-profit.md): the reduction for business land is the land tax booked as an
  expense from 2025 (§ 9 Nr. 1 Satz 1 GewStG as amended, § 36 Abs. 4b) – attribute `trade_tax` `land-tax` on
  Grundsteuer (SKR 03 2375, SKR 04 7680); `land_reduction` is what is stated beside it. The forms:
  `ProfitTax::income_tax_lines` (Anlage G Kz 10, 64, 66; Anlage S Kz 100, forms of 2025); filing duties and deadlines.
- Library: `Payslip::replaces`, `EventSet::recorded_payslips`, `PayrollProblem::Correction`,
  `PayrollError::ShortTerm`, `GermanTax::short_term`, `GermanInsurance::household`; `scripts/pap.py` reads
  `new BigDecimal(…)`.

## [0.20.0] – 2026-11-05

Payroll.

- [0013 Payroll](spec/0013-payroll.md), new: employments (`employment_described`) and payslips (`payslip_recorded`)
  with their items and figures, and what needs review – an employer that is not an owner, payslips of unknown
  employments, twice, outside the employment or a month, overlapping, or with figures the rules compute otherwise.
  Germany: the wage tax, solidarity surcharge and base of church tax by the Programmablaufplan 2026 of the BMF,
  translated mechanically from its XML pseudocode (`scripts/pap.py`) and tested against it on 600 cases; church tax
  by the state of the employer; the flat tax of 2 %. The social insurance of 2026: ceilings by the days insured,
  one-off payments within the ceilings of the year so far, rounding by the BVV, the transition range (§ 20 Abs. 2a SGB
  IV), minor employment, care with its surcharge, reductions and Saxony, the levies U1, U2 and U3. The
  Lohnsteuer-Anmeldung, the Beitragsnachweis per insurer, the postings of a payslip.
- [0009 Reports](spec/0009-reports.md): reports of the payroll (`payroll_fields`); mapping `de-lsta-2026`.
- [0007 Filings](spec/0007-filings.md): the kind `wage_tax_return`.
- Library: module `payroll` (`Employment`, `Payslip`, `PayItem`, `wage_tax`, `PayrollError`, `PayrollProblem`);
  `EventSet::employments`, `employment`, `payslips`, `payslips_for`, `payslip_figures`, `review_payroll`,
  `payroll_report`, `employees_paid`, `contribution_statement`; `Payslip::postings`; `Derivation::Payroll`;
  `ReportMapping::de_lsta_2026`; `FilingKind::WageTaxReturn`; names `payroll/*`, `de-lsta/*`, `de-bn/*`.

## [0.19.0] – 2026-11-05

Income tax of a person running a business.

- [0012 Taxes on profit](spec/0012-taxes-on-profit.md): income tax – the profit of the books with other income,
  deductions and losses the person states; the tariff of 2026 (§ 32a EStG) and splitting; the reduction for trade
  tax (§ 35 EStG); the solidarity surcharge with its exemption limit and transition zone; church tax without the
  reduction; advance payments (§ 37 EStG).
- Library: `EventSet::income_tax`, `IncomeTax`, `IncomeTaxFacts`, `income_tax_tariff`, `solidarity_surcharge`;
  names `de-est/*`.

## [0.18.0] – 2026-11-05

Taxes on profit: corporation tax, the solidarity surcharge and trade tax.

- [0012 Taxes on profit](spec/0012-taxes-on-profit.md), new: the taxable profit from the tax balance sheet – expenses
  not deductible and income exempt, holdings in corporations (§ 8b KStG, § 3 Nr. 40 EStG), donations, remunerations
  of partners, losses carried forward (§ 10d EStG) –; corporation tax by year (§ 23 KStG) and the solidarity
  surcharge; trade tax with the additions of § 8 and the reductions of § 9 GewStG, losses (§ 10a), rounding,
  allowances, the base amount of 3.5 % and the multiplier.
- [0004 Chart of accounts](spec/0004-chart-of-accounts.md): the attributes `profit` and `trade_tax`, on the 148
  accounts of SKR 03 and SKR 04 DATEV marks for corporation tax and trade tax.
- [0008 Parties](spec/0008-parties.md): `trade_tax_multiplier` in the configuration.
- Library: `EventSet::profit_tax`, `ProfitTax`, `TradeTax`, `ProfitTaxFacts`, `TaxSubject`, `Holding`,
  `ProfitTaxError`, `corporation_tax_rate`, `ProfitTax::fields`, `TradeTax::fields` (names `de-kst/*`, `de-gewst/*`);
  `Configuration::trade_tax_multiplier`. On a cash basis a booking counts on
  the day it is attributed to.

## [0.17.0] – 2026-11-05

The tax codes of DATEV's automatic accounts, and the cash discounts of SKR 03 and SKR 04.

- [0004 Chart of accounts](spec/0004-chart-of-accounts.md): the attribute `tax`, the tax code postings on an account
  carry – on the 163 accounts of the chart DATEV computes VAT on (`AM`, `AV`, Kontenrahmen SKR 03 and SKR 04 valid for
  2026) where a code of part 0001 says the same. Added to the chart of version 0.1: the 31 collective accounts of
  cash discounts granted and received (`S/AM`, `S/AV`), with names in German, English and French and their numbers in
  both charts; SKR 04 3900 translates into the deferred income of SKR 03 0990. Fixed: the names of SKR 03 8950, 3793
  and SKR 04 5793, which had taken in text of the accounts beside them.
- [0005 Documents](spec/0005-documents.md): the code lists are published under CC BY 4.0 with the specification.
- Library: `Chart::tax_code`.

## [0.16.0] – 2026-11-05

Withdrawn currencies, a financial year from the middle of a month, remaining terms, the E-Bilanz per legal form and
its reconciliation, the extension of XRechnung, code lists, sealed names and padded envelopes.

- [0001 Base types](spec/0001-base-types.md): the 21 currencies the euro replaced, with the month ISO 4217 withdrew
  them (`withdrawn`) and the rate the Council fixed (`fixed_rate`), converted after Regulation (EC) No 1103/97; the
  divisions of bitcoin and ether with their sources; units without a minor unit (XAU, XDR, XTS, XXX) are not
  currencies of the books. `basis` on a booking – one that counts in the commercial or the tax balance sheet only.
- [0004 Chart of accounts](spec/0004-chart-of-accounts.md): the attribute `term`, the remaining term of receivables
  and liabilities, on every account of the SKR that names one. Fixed in the chart of version 0.1: 21 accounts with a
  remaining term of more than one year (or of one to five, of more than five years) refined the account of up to one
  year; they now refine the account above it, and their names lose the term of the other.
- [0005 Documents](spec/0005-documents.md): the extension of XRechnung – sub-lines (BG-DEX-01) and payments for third
  parties (BG-DEX-09), read and written in UBL with the specification identifier of the extension; payments for
  third parties on transit items in a booking proposal. Codes are checked against the code lists of EN 16931
  (validation artefacts 1.3.16, `spec/data/codelists/en16931.json`) before an invoice is written.
- [0006 Encryption](spec/0006-encryption.md): sealed names in the member list; `until`, access for a time; envelopes
  padded to powers of two (ISO/IEC 9797-1, method 2); seeds in the key store of the operating system; the comparison
  with MLS sourced in RFC 9420.
- [0008 Parties](spec/0008-parties.md): `year_start_day`, a financial year that begins on the 2nd to the 28th of a
  month.
- [0009 Reports](spec/0009-reports.md): remaining terms per position (§ 268 Abs. 4 and 5 HGB); the Mussfelder of the
  E-Bilanz per group of legal forms (`legal_forms`, `mandatory_by_form`); the reconciliation to the tax balance sheet
  (Überleitungsrechnung) from the bookings with `basis`; which master data (GCD) the books give.
- Library: `Withdrawn`, `FixedRate`, `CurrencyDefinition::withdrawal` and `fixed_rate`, `CurrencyTable::convert_fixed`,
  `ParseError::Month`; `Configuration::year_start_day` and `year_start_date`; `Basis`, `Booking::basis` and
  `counts_in`, `EventSet::functional_balances_in`, `account_report_in`, `reconciliation`, `term_report`, `Terms`;
  `ReportMapping::legal_forms`, `mandatory_by_form`, `mandatory_for`; `InvoiceLine::sub_lines`, `ThirdPartyPayment`,
  `InvoiceData::third_party_payments`, `ProposalAccounts::transit`, `en16931::XRECHNUNG_EXTENSION`, `needs_extension`,
  `CodeLists`, `check_codes`, `WriteError::Code` and `Extension`; `Member::sealed_name`, `until`, `with_sealed_name`,
  `display_name`, `is_active_on`, `SealedName`, `MemberList::active_member` and `expired`, `Envelope::padded`.
  Balances and reports from accounts are those of the commercial balance sheet.

## [0.15.0] – 2026-11-05

Corrections, notifications, outdated filings, shortened balance sheets.

- [0005 Documents](spec/0005-documents.md): `document_corrected` – the data of a recorded document corrected by a
  later event, its original never replaced; reported – a correction of a document not recorded, or with another
  original. The intraday report camt.052 and the notification camt.054 are read like camt.053.
- [0007 Filings](spec/0007-filings.md): a filing is outdated when its content derived again differs from the one it
  was filed with – for every kind alike.
- [0009 Reports](spec/0009-reports.md): the shortened balance sheets of small and micro companies (§ 266 Abs. 1
  Satz 3 and 4 HGB) follow from the positions.
- [0010 Audit](spec/0010-audit.md): the data transfer of the GoBD names each account's number in the national chart.
- Library: `Payload::DocumentCorrected`, `EventSet::documents`, `DocumentProblem::UnknownCorrection` and
  `OriginalChanged`; `camt::read` takes camt.052 and camt.054 (`FORMAT_REPORT`, `FORMAT_NOTIFICATION`);
  `hgb_shortened`, `HgbSize`. `gobd::export` takes the national chart as a new last argument.

## [0.14.0] – 2026-11-05

The annual VAT return, the ten-day rule, fixed assets.

- [0011 Fixed assets](spec/0011-assets.md), new: the register – `asset_acquired`, `asset_disposed`; depreciation on a
  straight line by month, at once (low-value assets, § 6 Abs. 2 EStG) or in pools (§ 6 Abs. 2a EStG); book values;
  reported – assets of non-owners, duplicates, invalid ones, unknown, twice or early disposals. Reports of the register
  by `asset_groups`, `asset_fields` and `pools`; the German Anlage AVEÜR 2026 as `de-aveuer-2026.json`.

- [0009 Reports](spec/0009-reports.md): the German annual VAT return of 2026 (Umsatzsteuererklärung, form USt 2 A
  of the BMF letter of 29 December 2025) as the mapping `de-ust-2026.json`, over the calendar year; its Kennzahlen
  named in German and English. The form of 2025 and the exempt supplies outside the total turnover stay OPEN.
- [0007 Filings](spec/0007-filings.md): a `vat_return` is filed for a month, a quarter or a year; in Germany the
  advance return (`de-ustva`) or the annual return (`de-ust`).
- [0001 Base types](spec/0001-base-types.md): the tax code `de-out-ig-new-vehicle`, an intra-Community supply of a
  new vehicle to a buyer without a VAT identification number – Kz 44 of the advance return, Kz 744 of the annual
  return, not part of the recapitulative statement (§ 18a Abs. 6 Nr. 1 UStG).
- [0009 Reports](spec/0009-reports.md), Anlage EÜR 2025 and 2026: the accounts of depreciation reach their own lines
  instead of all line 130 – intangible assets 131, buildings and the home office 136, low-value assets 132, pools
  137, special depreciation 134, reductions under § 7g Abs. 2 EStG 138. The proceeds of fixed assets sold reach line
  19 (1.102) whatever their tax code – new member `accounts_first` of a mapping –, and the book values of assets sold
  at a gain line 39 (2.135); before, those of a sale at a gain had no line.
- [0001 Base types](spec/0001-base-types.md): the tax codes `de-out-exempt-letting` (§ 4 Nr. 12 UStG) and
  `de-in-13b-eu-service-7`, `de-in-13b-domestic-7` (reverse charge at 7 %).
- [0005 Documents](spec/0005-documents.md): under reverse charge and for intra-Community acquisitions, the VAT owed and
  deducted follows the rate of the tax code; the proposal takes the code at 19 %, as the invoice states no rate.
- [0001 Base types](spec/0001-base-types.md): `attributed` on a booking – the day a regularly recurring receipt or
  payment within ten days of the turn of the year counts on where profit is determined by receipts and payments
  (§ 11 EStG; BFH VIII R 34/12). [0002 Events](spec/0002-events.md): reported – an attribution outside the ten days.
  [0009 Reports](spec/0009-reports.md): `cash_basis` on a mapping, set for the Anlage EÜR.
- Library: `ReportMapping::de_ust_2026`; `Booking::attributed`, `ReportMapping::cash_basis`,
  `BookingProblem::Attribution`. `Booking` has a new member: code that writes it needs `attributed: None`.
  `Asset`, `AssetId`, `Disposal`, `Depreciation`, `AssetState`, `AssetFields`, `AssetProblem`,
  `Payload::AssetAcquired`, `Payload::AssetDisposed`, `EventSet::assets`, `EventSet::review_assets`,
  `EventSet::asset_report`, `ReportMapping::de_aveuer_2026`; `ReportMapping` has the new members `accounts_first`, `asset_groups`,
  `asset_fields`, `pools`.

## [0.13.0] – 2026-11-05

Customers and suppliers.

- [0008 Parties](spec/0008-parties.md): `relation_described` – what an organisation or a person is to an owner,
  customer or supplier or both, with the owner's number for them; bank accounts of organisations and persons; the role
  `contact`, whom to contact at a customer or supplier. Reported: a relation to a party not described, one number
  given to several parties. How an implementation offers the parties a document's seller or buyer may be: by VAT
  identification number, other tax number, bank account, name.
- Library: `Relation`, `RelationKind`, `BankAccount`, `RoleKind::Contact`, `Payload::RelationDescribed`,
  `EventSet::relations`, `EventSet::match_parties` with `PartyMatch` and `MatchBy`; `PartyProblem::UnknownParty` and
  `PartyProblem::NumberTaken`. `Organisation` and `Person` have the new member `bank_accounts`.

## [0.12.0] – 2026-11-05

Filings per customer.

- [0007 Filings](spec/0007-filings.md): the three ways a report content is derived – over the period, from the
  balances on the last day, per customer over the period; bookings a report per customer cannot place stay out of the
  filing and go to the review list.
- Library: `Derivation::Customers`, so that `EventSet::report_content` derives the recapitulative statement as it
  derives the other filings. A new variant of a public enum: code that matches on `Derivation` needs an arm for it.

## [0.11.0] – 2026-11-04

The recapitulative statement.

- [0009 Reports](spec/0009-reports.md): reports per customer – postings with a tax code whose rule has a `base`, per
  the customer's VAT identification number from the invoices the booking is based on (BT-48) or the organisation the
  buyer is; reported – a booking that names no such number, or several. The German recapitulative statement
  (Zusammenfassende Meldung, § 18a UStG) of 2026 as the mapping `de-zm-2026.json`: intra-Community supplies (`L`),
  services under § 3a Abs. 2 (`S`), triangular transactions (`D`).
- [0007 Filings](spec/0007-filings.md): the kind `recapitulative_statement`.
- [0008 Parties](spec/0008-parties.md): the AEAO 2026 on § 108 does not say whose holidays apply – no longer OPEN.
- Library: `EventSet::customer_report`, `CustomerProblem`, `ReportMapping::de_zm_2026`,
  `FilingKind::RecapitulativeStatement`.

## [0.10.0] – 2026-11-04

Short financial years.

- [0008 Parties](spec/0008-parties.md): the financial year that holds a day – twelve months from the first day of the
  month `year_start`; where a configuration changes `year_start`, the year before ends the day before it and the
  year after begins on it, as § 8b EStDV allows. A financial year that begins within a month stays OPEN.
- [0008 Parties](spec/0008-parties.md): reported – a change of `year_start` from a day that does not begin the new
  year, which would make two short years.
- [0004 Chart of accounts](spec/0004-chart-of-accounts.md): the result for the year follows short financial years.
- Library: `EventSet::financial_year`, `Date::previous`, `PartyProblem::YearChangedWithin`; `EventSet::financial_year_start` and the result on a
  balance sheet follow short years.

## [0.9.0] – 2026-11-04

Reopening a closed period.

- [0002 Events](spec/0002-events.md): `period_reopened` with `closing` – the hash of the closing's event – and a
  `reason`, never empty. From the reopening on, the period takes bookings and configurations again; what was written
  between closing and reopening stays late. Reported: a reopening of something that is not a closing, and a closing
  reopened twice – the first reopening applies.
- [0010 Audit](spec/0010-audit.md): a period is reopened only by an event of its own with a reason, which deletes
  nothing.
- Library: `Payload::PeriodReopened`, `EventSet::reopenings`, `ClosingProblem::UnknownClosing`,
  `ClosingProblem::ReopenedTwice`; `EventSet::closed_until` leaves reopened closings out.

## [0.8.0] – 2026-11-04

How the result of a year reaches equity on a balance sheet – without a closing booking.

- [0004 Chart of accounts](spec/0004-chart-of-accounts.md): income and expense accounts carry on between years; a
  balance sheet shows their balances in the owner's financial year on the result for the year, those before it on
  the retained earnings – in the chart 0.1 the accounts of PCG 12 and 11, § 266 Abs. 3 A. V. and A. IV. HGB. What
  becomes of a result is an ordinary booking from the retained earnings. A short financial year and the
  Bilanzgewinn (§ 268 Abs. 1 HGB) are OPEN.
- [0009 Reports](spec/0009-reports.md): income and expense accounts without a position fall into the positions of
  those two accounts. A balance sheet now balances, also as a filing (E-Bilanz).
- Library: `EventSet::account_report` shows the result on equity; `EventSet::financial_year_start`,
  `Chart::result_accounts`, `Chart::result_for_the_year_v0_1`, `Chart::retained_earnings_v0_1`.

## [0.7.3] – 2026-10-31

No change to the protocol or the library's interface.

- The library on [crates.io](https://crates.io/crates/librotenado), published by CI on every version tag. The crate
  carries the reference data of `spec/data/` (CC BY 4.0) – its licence is `MIT AND CC-BY-4.0` – but not the test
  invoices.
- The documentation at librotenado.dev is built with Jekyll and Just the Docs, as falkOSS projects build theirs;
  the addresses stay, the old introduction and overview forward.

## [0.7.2] – 2026-10-29

No change to the protocol or the library's interface.

- Dependencies at least 14 days old, as falkOSS projects keep them: `hpke` 0.14, `lopdf` 0.45 and `roxmltree` 0.21.1
  are the lowest versions `Cargo.toml` asks for; `scripts/check-age.py` checks `Cargo.lock`.
- CI on Linux and macOS, `cargo deny` for advisories, licences and sources; the licence check and the sign-off from
  falkoss/starterpack.

## [0.7.1] – 2026-10-29

- [0007 Filings](spec/0007-filings.md): a report content without any amount leaves `fields` out instead of being
  refused when read – a VAT return with nothing to report is filed all the same. Before, such a filing could be
  written but not read back.

## [0.7.0] – 2026-10-29

The interface between an implementation and the adapters that submit filings to authorities, no longer a proposal.

- [0007 Filings](spec/0007-filings.md): what implementation and adapter send each other as types – `submission`
  (the filing, its filer as `organisation` or `person`, `test`), `submission_status`, `receipt` (bytes in base64url
  without padding, as in part 0006) and `adapter_error` –; how a status becomes an event and a receipt a document;
  an adapter refuses a submission whose filer is not the filing's. The implementation authenticates itself to the
  adapter with a bearer token (RFC 6750).
- Library: `Submission`, `Filer`, `SubmissionError`, `SubmissionStatus`, `SubmissionState`, `Receipt`,
  `AdapterError`; `Submission::new`, `Submission::check`, `Receipt::original`, `SubmissionStatus::payload`.

## [0.6.0] – 2026-10-29

What books need to be shared between devices and people: the parties they deal with, how invoices are written, and
invoice numbers no two devices write twice.

- [0008 Parties](spec/0008-parties.md): organisations and persons carry how to reach them (`contact`: address, whom
  to contact, telephone, e-mail, electronic address, buyer reference); customers and suppliers are parties of the
  books like owners, with an empty legal form where it is not known.
- [0008 Parties](spec/0008-parties.md): `invoicing_configured` – an owner's prefix of invoice numbers, days until
  due and account – and `series_assigned` – each device's series of invoice numbers for an owner, so that devices
  offline never write the same number; a series assigned to several devices is for review.
- Library: `Contact`, `Invoicing`, `Series`, `Payload::InvoicingConfigured`, `Payload::SeriesAssigned`,
  `EventSet::invoicing`, `EventSet::series`, `PartyProblem::SeriesTaken`; `Organisation::contact`, `Person::contact`.

## [0.5.0] – 2026-10-29

End-to-end encryption, so that books travel between devices through relays that cannot read them.

- [0006 Encryption](spec/0006-encryption.md) specified and implemented: Ed25519, HPKE (RFC 9180) with X25519 and
  ChaCha20Poly1305, XChaCha20-Poly1305, HKDF-SHA256 and HMAC-SHA256; members and their keys from a seed; the chain of
  books keys; the ordered member list and the six rules every member checks; envelopes for events and originals;
  signed requests to relays and what a relay offers; invitations to add a device; recovery codes in Crockford's
  base32.
- Library: `MemberKeys`, `MemberId`, `ReceivingKey`, `Member`, `MemberRole`, `Rights`, `BooksKey`, `Grant`,
  `KeyChange`, `MemberRecord`, `MemberList`, `RecordProblem`, `Envelope`, `EnvelopeContent`, `Bytes`,
  `request_signature`, `verify_request`, `verify`, `Invitation`, `JoinRequest`, `RecoveryCode`, `EncryptionError`.

## [0.4.1] – 2026-10-29

- [0005 Documents](spec/0005-documents.md): a sale under reverse charge to a buyer abroad is a service to another EU
  country (`de-out-eu-service`, § 3a Abs. 2 UStG), no longer a domestic one (`de-out-13b`); `de_tax_code` takes the
  country of the other party of the invoice – the seller of a purchase, the buyer of a sale.
- [0005 Documents](spec/0005-documents.md): `en16931::attach_to_pdf` adds the Factur-X extension schema to the list
  of extension schemas a PDF/A-3 already has, instead of a second list – XMP allows a property only once, and PDF/A
  validators rejected the metadata –, and replaces the document's metadata in place.

## [0.4.0] – 2026-10-29

What the first release of spezado needs: English names of the German report positions, opening balances, and the
facts that move deadlines – the region whose public holidays apply and the permanent extension of VAT returns.

- [0009 Reports](spec/0009-reports.md): English names of the positions of the German reports – the HGB statements,
  the VAT return and the Anlage EÜR –, a translation of their own; the German wording is the one that counts.
- [0004 Chart of accounts](spec/0004-chart-of-accounts.md): opening balances are booked against the opening balance
  sheet, a memo account (`Chart::opening_balances_v0_1`); balances carry on between years by themselves.
- [0008 Parties](spec/0008-parties.md): a configuration names the `region` whose public holidays move the owner's
  deadlines (ISO 3166-2, `Region`), and a VAT scheme whether its deadlines are `extended` for good (§ 46 UStDV).

## [0.3.0] – 2026-10-29

Sets of books as a whole – their identity, transactions shared between them, how each owner keeps its books, closed
periods –, the review of bookings and reversals as rules of the protocol, every expense account its line of the
Anlage EÜR 2025 and 2026, and bank statements read from camt.053, MT940 and the CSV files of banks.

- [0002 Events](spec/0002-events.md): every set of books is founded with an identity (`books_founded`), named in the
  envelope of encrypted events (part 0006); not founded or founded twice is for review.
- [0001 Base types](spec/0001-base-types.md), [0002 Events](spec/0002-events.md): a booking may name a `transaction`
  it shares with bookings in other sets of books – a bill split between a business and its owner's private books –,
  with the identities of those sets; whoever holds several checks that the sides exist, name each other, have the
  same date and are reversed alike.
- [0008 Parties](spec/0008-parties.md): how an owner keeps its books from a date on (`owner_configured`):
  functional currency, start of the financial year, accounting and VAT scheme with basis and period of advance
  returns, with the codes for Germany; a posting before an owner's first configuration and a configuration of a
  non-owner are for review.
- [0002 Events](spec/0002-events.md), [0010 Audit](spec/0010-audit.md): closing an owner's books up to a date
  (`period_closed`) with the state it was decided on and the software the figures were derived with; events it had
  not seen, and bookings or configurations written later into the closed period, are for review.
- [0002 Events](spec/0002-events.md): the review of bookings and reversals as rules of the protocol – invalid
  bookings, reversals of what is not a recorded booking, double reversals, and reversals that do not cancel exactly.
- [0008 Parties](spec/0008-parties.md): the configuration names the national chart an owner works with (`chart`,
  `de-skr03`, `de-skr04`), so that every device shows the same.
- [0009 Reports](spec/0009-reports.md): the Anlage EÜR of 2026 (BMF letter of 1 September 2026), with the
  Kennzahlen of 2025; the German names of its fields in the wording of the form of 2026.
- [0009 Reports](spec/0009-reports.md): report mappings can leave accounts out (`excluded`); a reversal counts in
  the field of the posting it cancels, also where the side decides the field. The Anlage EÜR 2025 and 2026 gives every
  expense account its line after the instructions to the form – 244 accounts, most of them from SKR 03/04, had fallen
  to the line of other expenses –, leaves out what a cash basis does not have, and books commuting and the proceeds of
  assets sold at a loss as the form asks.
- [0005 Documents](spec/0005-documents.md): bank statements – account, period, balances, entries with their
  transactions (`statement_data`) –, read from ISO 20022 camt.053 in the versions 001.02 and 001.08 that German banks
  deliver; a booking names the entries of a statement it books (`entries`, part 0001); entries booked twice, entries
  of no recorded statement, entries two statements show, and statements that do not close at the balance of their
  account (the one opened with the attribute `iban`, part 0004) are for review.
- Library: `StatementData`, `StatementAccount`, `StatementEntry`, `EntryDetail`, `Counterparty`, `EntryReference`,
  `Document::statement`, `Booking::entries`, `camt::read`, `EventSet::statements`, `EventSet::booked_entries`,
  `EventSet::review_statements`, `StatementProblem`.
- [0005 Documents](spec/0005-documents.md): statements read from SWIFT MT940 as German banks write it – the account
  from BLZ and account number, the structured field `:86:` with its SEPA references – and from the CSV files of banks,
  their columns found by name; one entry point tells the formats apart. Library: `read_statements`, `ReadStatement`,
  `ReadError`, `mt940::read`, `bank_csv::read`.
- Library: `EventSet::review_bookings`, `BookingProblem`, `Booking::cancels`, `Configuration::chart`,
  `ReportMapping::de_euer_2026`, `ReportMapping::excluded`.
- Library: `BooksId`, `Payload::BooksFounded`, `EventSet::books`, `EventSet::review_books`, `Transaction`,
  `TransactionId`, `Booking::transaction`, `review_transactions`, `Configuration`, `VatScheme`, `VatBasis`,
  `ReturnPeriod`, `RegimeCode`, `Payload::OwnerConfigured`, `EventSet::configuration`, `Closing`,
  `Payload::PeriodClosed`, `EventSet::closings`, `EventSet::closed_until`, `EventSet::review_closings`; new problems
  `PartyProblem::NotConfigured`, `PartyProblem::ConfigurationOfNonOwner`, `BooksProblem`, `TransactionProblem`,
  `ClosingProblem`.

## [0.2.0] – 2026-10-28

German law: e-invoices after EN 16931 in full, the reports and the E-Bilanz, the GoBD export, foreign currency,
filings, and the standard charts SKR 03 and SKR 04.

- [0001 Base types](spec/0001-base-types.md): the currency table of version 0.1, `spec/data/currencies.json` – every
  ISO 4217 currency with a minor unit (list of 2026-09-17), and `x-btc`, `x-eth`; type `currency_table`.
- [0004 Chart of accounts](spec/0004-chart-of-accounts.md): balances per owner, account and currency on a date, and
  the trial balance rolled up the hierarchy.
- [0004 Chart of accounts](spec/0004-chart-of-accounts.md): the harmonised chart of version 0.1,
  `spec/data/chart.json` – six roots by kind, one account for every account of the French PCG (version of
  1 January 2026), groups of mixed kind split – with the translation `fr-pcg` and names in English and French; the
  kind `memo` for commitments and the opening and closing balance sheet.
- [0001 Base types](spec/0001-base-types.md): translation data as root objects of type `names` – in German, English and
  French: accounts, euro and cent, tax codes, the positions of the HGB in the wording of the law, and the fields of the
  VAT return and the Anlage EÜR in the wording of the official forms; tax codes on postings, per country in a
  `tax_table` – the German one in `spec/data/tax/de.json`.
- [0004 Chart of accounts](spec/0004-chart-of-accounts.md): seven accounts the HGB distinguishes and the PCG does not
  (affiliated companies, companies linked by participating interests, reserve for shares in a controlling company).
- [0009 Reports](spec/0009-reports.md): report mappings per country and version, from accounts and from tax codes; the
  German balance sheet (HGB § 266), profit and loss account (§ 275 Abs. 2) and VAT return of 2026 and the Anlage EÜR
  of 2025, as drafts for review by tax advisers; reports over a period combine tax codes, accounts and the settlement
  of VAT with the tax office. The chart grows by twenty accounts the Anlage EÜR distinguishes.
- [0004 Chart of accounts](spec/0004-chart-of-accounts.md): translations of DATEV's standard charts SKR 03 and SKR 04,
  valid for 2026 (`de-skr03`, `de-skr04`), every account of classes 0 to 8 in its HGB position, both reversible: the
  chart grows by 1,514 accounts, with names in German, English and French – drafts for review by tax advisers.
- [0007 Filings](spec/0007-filings.md): filings derived from the books – VAT return, income statement on a cash
  basis, annual accounts (E-Bilanz) – with the content of their reports, the events of preparing, submitting,
  accepting and rejecting them, their review, and the REST interface of adapters such as the German one for ELSTER.
- [0001 Base types](spec/0001-base-types.md): postings in foreign currency carry the exchange rate and the amount in
  the owner's functional currency (`exchange`); converted, a booking balances as well; reports use the converted
  amounts, and the GoBD export lists rate and amounts in the functional currency.
- [0009 Reports](spec/0009-reports.md): the E-Bilanz (§ 5b EStG) in the taxonomy 6.10 – balance sheet and profit
  and loss account by nature of expense, derived from the HGB down to the Mussfelder and catch-all positions, sales
  by VAT; tax rules that apply `within` a position, and the `mandatory` positions of a report.
- [0005 Documents](spec/0005-documents.md): the data of an invoice or credit note (`invoice_data`: parties, dates,
  VAT breakdown, lines, totals, after EN 16931); translation of electronic invoices in UBL and CII – XRechnung,
  ZUGFeRD and Factur-X PDFs –, tested with the XRechnung test suite of KoSIT; booking proposals with German tax
  codes; writing XRechnung 3.0 in UBL and CII and attaching it to a PDF/A-3 as ZUGFeRD, after checking the terms
  XRechnung requires. The invoice data is the semantic model of EN 16931 in full – notes, references, preceding
  invoices, payee and tax representative, delivery and invoicing period, payment instructions with transfers, card
  and SEPA direct debit, allowances and charges on the invoice and its lines, attached documents kept by hash, item
  identifiers, classifications and attributes, VAT in the accounting currency, prepaid amounts and rounding. Every
  standard and CIUS test invoice of the XRechnung test suite is read, written in UBL and CII and read back unchanged;
  the continuous integration has the KoSIT validator 1.6.3 with the XRechnung configuration 3.0.2 accept every
  written file.
- [0010 Audit and retention](spec/0010-audit.md): what the protocol guarantees for audits; for Germany the retention
  periods of § 147 AO, the requirements of the GoBD (as amended 2024 and 2025) against the protocol for the
  procedural documentation, and the data transfer (Z3) after the Beschreibungsstandard.
- Library: `CurrencyTable::v0_1()`, `EventSet::balances`, `EventSet::trial_balance`, `Balances`, `Chart::v0_1()`,
  `ChartTranslation::fr_pcg()`, `Names`, `AccountKind::Memo`, `TaxCode`, `TaxTable`, `ReportMapping`,
  `EventSet::period_report`, `EventSet::account_report`, `InvoiceData`, `en16931::read`, `en16931::read_pdf`,
  `en16931::write_ubl`, `en16931::write_cii`, `en16931::attach_to_pdf`, `propose_booking`, `gobd::export`,
  `ChartTranslation::de_skr03()`, `ChartTranslation::de_skr04()`, `ReportMapping::de_ebilanz_bs_6_10()`,
  `ReportMapping::de_ebilanz_is_gkv_6_10()`, `Exchange`, `Posting::functional`, `EventSet::functional_balances`,
  `Filing`, `EventSet::report_content`, `EventSet::filings`, `EventSet::review_filings`; dependencies `roxmltree`,
  `base64`, and `lopdf` for the feature `pdf`.

## [0.1.0] – 2026-10-28

The first draft of the protocol.

### Specification

- [0001 Base types](spec/0001-base-types.md): money as an exact count of a currency's base unit
  (`{"currency": "EUR", "base_units": "1240"}`); currency codes from ISO 4217 or beginning with `x-`; definitions of
  how a currency divides – `subdivisions`, e.g. `[100]` for EUR – as reference data, names by language as keys
  `<code>/<stage>`; decimal numbers for prices and rates; amounts and numbers in one written form only; dates,
  account identifiers, postings that name their owner, bookings that balance for every owner in every currency.
- [0002 Events and synchronisation](spec/0002-events.md): immutable events as root objects with a `kind`, hybrid
  logical clocks, a hash chain per device, merging by union, forks, gaps and broken links reported rather than
  resolved; the chart a set of books uses (`chart_selected`) and accounts of its own (`account_opened`), with
  postings on unknown accounts for review.
- [0003 Canonical encoding](spec/0003-canonical-encoding.md): byte-exact JSON after RFC 8785 as the basis of event
  hashes, taken over the event as received so that members of later versions survive; objects and their types
  (`type` on root objects, `kind` for varieties); one form of "none"; no duplicate members; strings not normalised
  (NFC recommended).
- [0004 Chart of accounts](spec/0004-chart-of-accounts.md): the form of the harmonised chart – accounts identified by
  UUIDs, without names, in a hierarchy with attributes – and translations of national charts. The accounts
  themselves are not yet specified.
- [0005 Documents](spec/0005-documents.md): invoices, credit notes, receipts and bank statements as records of their
  own – identity, kind, number, date, day received – with the file they came as, the original, as an artefact
  identified by its hash; no document without its original, a note on the posting instead. Every hash is written
  `sha256:…`.
- [0006 Encryption](spec/0006-encryption.md): proposal, inspired by any-sync – an ordered list of members and keys
  beside the unordered events, a books key wrapped per member, a chain of keys that keeps the history readable.
- [0007 Filings](spec/0007-filings.md): proposal – filings derived from a recorded state of the books, never changed
  but corrected, answers of authorities as documents, adapters over HTTPS, credentials outside the protocol.
- [0008 Parties](spec/0008-parties.md): every set of books belongs to at least one organisation or person –
  organisations with legal form, registers, tax numbers and their capital in whole shares of a nominal amount, persons
  with tax numbers, roles and the shares they hold.

### Library

- `librotenado` 0.1.0 implements 0001–0005 and 0008 (`Money`, `Currency`, `CurrencyDefinition`, `Decimal`,
  `Booking`, `Event`, `EventSet`, `Chart`, `Document`, `Organisation`, `Person`, …), with the example `quickstart`.

### Documentation

- The documentation site (`docs/`, built with mdBook) for librotenado.dev: introduction, specification, a guide to the
  library and the API documentation.
