# 0009 Reports

Version 0.16, draft. Implemented in the reference library (`ReportMapping`, `EventSet::account_report`,
`EventSet::period_report`, `EventSet::customer_report`).

Books end in national reports: a balance sheet, a profit and loss account, a VAT return, a tax return. Each country
prescribes their positions, and many change every year. A **report mapping** says how the harmonised chart (part
0004) and the tax codes (part 0001) fall into the positions of **one version** of one report.

**The protocol publishes the mappings**, per country, in a new version whenever the report changes – for most tax
forms every year. A mapping is a draft until tax advisers of its country have reviewed it.

## Report mappings

A report mapping is a root object of type `report_mapping`:

| Member | Content |
|---|---|
| `report` | the report, e.g. `de-hgb-266`, `de-ustva` |
| `country` | the country, ISO 3166-1 alpha-2 |
| `version` | the version of the report – a year, a taxonomy version |
| `valid_from` | the first day of the periods it applies to |
| `into` | the harmonised chart it maps, as `name/version` |
| `status` | `draft` or `reviewed` – reviewed by tax advisers of the country |
| `accounts` | account → position; absent for a report computed from tax codes alone |
| `credit_accounts` | account → position for a credit balance, where it differs; absent when none |
| `excluded` | accounts the report leaves out; absent when none |
| `vat_accounts` | `output` and `input`: the accounts that hold VAT owed and deductible VAT |
| `vat_settlement` | `debit` and `credit`: the fields for VAT paid to and refunded by the tax office |
| `taxes` | per tax code, the fields it fills (below); absent for a report computed from accounts alone |
| `mandatory` | positions to state even without an amount (the E-Bilanz below); absent when none |
| `accounts_first` | accounts whose position applies before the `base` of a tax rule – e.g. the proceeds of fixed assets sold, which the Anlage EÜR wants on line 19 whatever their VAT; absent when none |
| `cash_basis` | `true` for a report that counts receipts and payments (§ 11 EStG): it takes a booking's `attributed` day where given (part 0001); absent otherwise |

### Reports from accounts

- **An account falls into the position of its own mapping or of the nearest account it refines.** One entry for a
  group covers every account below it – of the chart and opened in the books – unless one of them has its own.
- **The side can follow the balance.** Where `credit_accounts` names a position for an account, a credit balance
  falls there: a bank account in overdraft is a liability to a credit institution, not cash.
- **Some accounts are left out.** An account in `excluded`, and every account below it without a mapping of its own,
  falls into no position – imputed costs, or provisions in an income statement on a cash basis. Mappings of the
  accounts above an excluded one do not reach below it.
- **A report on a date** – a balance sheet – takes the balances (part 0004) of the accounts that fall into a position,
  for one owner (part 0008), in base units of the owner's functional currency – postings in foreign currency by their
  converted amount (part 0001) –, debit positive. Presenting it – signs, totals, subtotals – is a matter of
  the report.
- **The result on a balance sheet.** Income and expense accounts that fall into no position show their balances on
  the result for the year and the retained earnings (part 0004), and fall into the positions of those accounts.

### Reports over a period

A report over a period – a profit and loss account, a VAT return, an income statement on a cash basis – takes the
postings of one owner in the bookings dated within the period, one by one:

1. **With a tax code that has a rule** (below) – one whose `within`, if it has one, holds the posting's account: its
   field, and nothing else – unless the rule has no `base` and the
   posting is on no VAT account; then the posting falls to 3.
2. **Without a tax code, on a VAT account**: the field of `vat_settlement` for its side – a payment to the tax office
   on the debit, a refund on the credit.
3. **Otherwise**: the position of its account. Its amount counts positive on the normal side of the account's kind –
   income credit, expenses debit; where `credit_accounts` distinguishes the sides of an account, on the side mapped.

A reversal (part 0002) counts on the side of the posting it cancels, with the opposite amount, so that it cancels in
the same field – also where the side decides the field: a reversed VAT payment is no refund.

#### Tax codes

A VAT return depends on the tax treatment of each posting, not on the account alone. A rule in `taxes` is `tax` – a
tax code – and the fields it fills:

| Member | Postings with the code … | Value |
|---|---|---|
| `base` | on accounts that hold no VAT | the net amount: credit positive for sales, debit positive for purchases |
| `output` | on the output VAT accounts | VAT owed, credit positive |
| `input` | on the input VAT accounts | deductible VAT, debit positive |

An account holds VAT if it is one of `vat_accounts` or refines one. A reverse charge purchase fills all three: the
net amount, the VAT the recipient owes, and the same VAT deducted.

### Reports per customer

A report per customer – the recapitulative statement of supplies to other member states of the EU – takes the same
postings, but only those with a tax code whose rule has a `base`, on accounts that hold no VAT. Each counts on the
field `<VAT identification number>/<base>`, e.g. `FR40303265045/S`: the customer's VAT identification number with its
country prefix, a slash, and the rule's `base`. The amount is the net amount, credit positive; reversals and credit
notes reduce it, and a field whose sum is zero is left out.

The customer's VAT identification number is taken from the documents the booking is based on (part 0005): the
buyer's VAT identifier on an invoice or credit note (BT-48) or, where the invoice names none, the tax number of scheme
`vat` of the organisation the buyer is (`party`, part 0008). An implementation MUST report, and MUST NOT silently
resolve:

- **No VAT identification number** – a booking with such a posting whose documents name no VAT identification number
  of the customer; it is left out of the report.
- **Several VAT identification numbers** – a booking whose documents name more than one; it is left out, too. Each
  customer's sales are booked on their own.

### Reports of the payroll

A report of the payroll – the German Lohnsteuer-Anmeldung – takes no postings but the payslips (part 0013): its
member `payroll_fields` names, per field, the figures it sums over the payslips of the filer for periods ending in the
period of the report. A name `<figure>@<community>` counts only payslips of employees whose church tax goes to that
religious community.

## Values of the law

The limits, rates, allowances and tariffs a country's rules compute with are data, not code
([`law/de.json`](data/law/de.json), type `law_values`), so that the rules can be reviewed where they are used: per
value its `key` (`sv.health_ceiling`), the day it applies `from` – until the next value of the same key –, the
`value` in its `unit` (`EUR`, `EUR/year`, `EUR/month`, `EUR/day`, `percent`, `factor`, `days`), the provision
(`law`) with its `url`, and the `status` of its review: `draft` until a tax adviser has reviewed it, then who did and
when. An implementation computes with the value that applies on the first day of the year concerned.

Some values are set or confirmed anew for every year, by ordinance or announcement. Such a value counts only for the
year it is published for, and has a row of its own for each, also where it stays the same: an implementation MUST NOT
take that of the year before, and names what is missing instead. Part 0013 says which they are for the payroll; the
tariff of income tax is another. A value the law itself sets – the rate of § 241 SGB V, a limit of the HGB – applies
until the law changes. The rulebook at
[librotenado.dev/rules](https://librotenado.dev/rules/) is written from the same data and from the library when the
documentation is built.

## The rulebook

The rules are published for review where nobody needs to read code: the rulebook at
[librotenado.dev/rules](https://librotenado.dev/rules/), written by the library when the documentation is built
(`examples/rulebook.rs`), with

- every account of the national charts with its attributes and its position in each report, and the tax codes with
  the fields they fill;
- the values of the law (above), with their provisions and the state of their review;
- **calculators** – a payslip, income tax, corporation and trade tax – that run the library itself in the browser,
  compiled to WebAssembly (`librotenado::calculator`, `examples/calculator.rs` for `wasm32-wasip1`, run by a shim of
  the five functions of WASI it imports, `docs/assets/js/wasi.js`), with the way of computing: for the wage tax every
  value of the Programmablaufplan with the BMF's explanation (`payroll::wage_tax_steps`);
- **review cases** ([`cases/de.json`](data/cases/de.json)): typical cases with the figures expected of them, each a
  test of the library (`tests/cases.rs`) and a page; a tax adviser confirms a case or reports what it should be, its
  `status` records which.

## The German reports

| Report | File | Source |
|---|---|---|
| Balance sheet, HGB § 266 | [`de-hgb-266-2026.json`](data/reports/de-hgb-266-2026.json) | [§ 266 HGB](https://www.gesetze-im-internet.de/hgb/__266.html) |
| Profit and loss account by nature of expense, HGB § 275 Abs. 2 | [`de-hgb-275-gkv-2026.json`](data/reports/de-hgb-275-gkv-2026.json) | [§ 275 HGB](https://www.gesetze-im-internet.de/hgb/__275.html) |
| Income statement on a cash basis 2026 (Anlage EÜR, § 4 Abs. 3 EStG) | [`de-euer-2026.json`](data/reports/de-euer-2026.json) | BMF letter of 1 September 2026, IV C 6 - S 2142/00024/010/001 ([BMF](https://www.bundesfinanzministerium.de/Content/DE/Downloads/BMF_Schreiben/Steuerarten/Einkommensteuer/2026-09-01-anlage-EUER-2026.html)) |
| Income statement on a cash basis 2025 (Anlage EÜR, § 4 Abs. 3 EStG) | [`de-euer-2025.json`](data/reports/de-euer-2025.json) | BMF letter of 29 August 2025, IV C 6 - S 2142/00023/010/001 ([BMF](https://www.bundesfinanzministerium.de/Content/DE/Downloads/BMF_Schreiben/Steuerarten/Einkommensteuer/2025-08-29-anlage-EUER-2025.html)) |
| VAT return 2026 (Umsatzsteuer-Voranmeldung) | [`de-ustva-2026.json`](data/reports/de-ustva-2026.json) | BMF letter of 29 December 2025, III C 3 - S 7344/00039/007/036, form USt 1 A ([BMF](https://www.bundesfinanzministerium.de/Content/DE/Downloads/BMF_Schreiben/Steuerarten/Umsatzsteuer/2025-12-29-vordruckmuster-USt-voranmeldung-2026.html)) |
| Register of fixed assets 2026 (Anlage AVEÜR) | [`de-aveuer-2026.json`](data/reports/de-aveuer-2026.json) | as the Anlage EÜR 2026; see part 0011 |
| Annual VAT return 2026 (Umsatzsteuererklärung) | [`de-ust-2026.json`](data/reports/de-ust-2026.json) | BMF letter of 29 December 2025, III C 3 - S 7344/00040/008/034, form USt 2 A ([BMF](https://www.bundesfinanzministerium.de/Content/DE/Downloads/BMF_Schreiben/Steuerarten/Umsatzsteuer/2025-12-29-muster-USt-erklaerung-2026.pdf?__blob=publicationFile&v=5)) |
| Recapitulative statement 2026 (Zusammenfassende Meldung) | [`de-zm-2026.json`](data/reports/de-zm-2026.json) | [§ 18a UStG](https://www.gesetze-im-internet.de/ustg_1980/__18a.html) |
| VAT return 2027 (Umsatzsteuer-Voranmeldung) | [`de-ustva-2027.json`](data/reports/de-ustva-2027.json) | BMF letter of 18 December 2026, III C 3 - S 7344/00039/008/033 ([BMF](https://www.bundesfinanzministerium.de/Content/DE/Downloads/BMF_Schreiben/Steuerarten/Umsatzsteuer/2026-12-22-vordruckmuster-USt-voranmeldung-2027.html)) |
| Annual VAT return 2027 (Umsatzsteuererklärung) | [`de-ust-2027.json`](data/reports/de-ust-2027.json) | BMF letter of 18 December 2026, III C 3 - S 7344/00040/009/031, form USt 2 A ([BMF](https://www.bundesfinanzministerium.de/Content/DE/Downloads/BMF_Schreiben/Steuerarten/Umsatzsteuer/2026-12-21-muster-USt-erklaerung-2027.pdf?__blob=publicationFile&v=7)) |

The Kennzahlen these mappings use are the same on the forms of 2026 and 2027. The mappings of the HGB and of the
recapitulative statement carry the year 2026 and serve 2027, too: §§ 266 and 275 HGB and § 18a UStG have not changed in
what they say. The Anlagen EÜR and AVEÜR of 2027 are not published (OPEN): there is no mapping for them, and that of
2026 MUST NOT be taken in their place.

- **Positions of the HGB** are written as their place in the law: `aktiv.B.II.1` is § 266 Abs. 2 B. II. 1.
  (receivables from trade), `passiv.C.2` § 266 Abs. 3 C. 2., `gkv.6.a` § 275 Abs. 2 Nr. 6 Buchst. a. Positions the
  HGB does not list, which a French account may still carry – formation expenses, regulated provisions, investment
  grants – are written `aktiv.extra.…` and `passiv.extra.…`; a German set of books does not use those accounts.
- **Shortened balance sheets:** a small company (§ 267 Abs. 1 HGB) needs to show only the items with letters and Roman
  numerals, a micro company (§ 267a) only those with letters
  ([§ 266 Abs. 1 Satz 3 and 4 HGB](https://www.gesetze-im-internet.de/hgb/__266.html)). They follow from the
  positions: each amount counts on its nearest position of a letter and, for a small company, a Roman numeral –
  `aktiv.A.II.1` on `aktiv.A.II` or `aktiv.A`, `passiv.C.2` on `passiv.C` (`hgb_shortened`). Which size applies is the
  company's to determine.
- **Names of the positions** stand in the translation data (part 0001) under `<report>/<position>`: the German names
  of the HGB positions are the wording of the law, those of the VAT return and the Anlage EÜR the wording of the
  official forms of the BMF letters named above (`de-ustva/81`, `de-euer/2.280`) – of the latest year where a form
  refers to its own lines (`Übertrag in Zeile 77`). The English names are a translation of their own, to read the
  reports by; the German wording is the one that counts.
- **Fields of the VAT return** are its Kennzahlen (`81`, `66`, …). The fields the form computes or asks for directly –
  the totals, the advance payment (Kz 83), the special advance payment (Kz 39), the yes/no questions – are not part of
  the mapping.
- **Fields of the annual VAT return** are the Kennzahlen of form USt 2 A (`177`, `320`, …), over the calendar year (§ 18
  Abs. 3 UStG). As in the advance return, the form computes the tax at the standard and reduced rates and the totals;
  the advance payments of the year (line 125), the balance (Kz 816, 820; lines 124 and 126 on the form of 2027) and the
  yes/no questions are not part of the mapping. Exempt supplies without deduction (`de-out-exempt`) fall to Kz 240,
  those that belong to the total turnover of § 19 Abs. 2 UStG; the letting of land (`de-out-exempt-letting`, § 4 Nr. 12)
  to Kz 286. The other exempt supplies outside the total turnover (Kz 287) need a tax code of their own (OPEN). The form
  of 2025 is not part of this version (OPEN).
- **Fields of the Anlage EÜR** are its section and Kennzahl (`1.112`, `2.280`, `5.122`): the same Kennzahl appears in
  more than one section. Income falls into its line by its tax code – taxable, exempt or zero-rated, small business –,
  expenses by their account; VAT received and deductible VAT by tax code, VAT paid to and refunded by the tax office by
  `vat_settlement`; withdrawals and contributions of the proprietor by the side of their account. The EÜR counts
  receipts and payments when they occur (§ 11 EStG), so a set of books that determines its profit this way dates its
  bookings when paid; both mappings are `cash_basis`, so that a regularly recurring payment within ten days of the
  turn of the year counts in the year it belongs to (part 0001). The lines the form computes – totals, the profit, its corrections – are not part of the
  mapping.
- **Every expense account has its line**, after the instructions to the form (Anleitung zur Anlage EÜR 2026): an
  account falls to the line of other expenses (`2.183`, line 61) only by a mapping of its own, never as the default
  of its group. From the standard charts SKR 03/04, for example: telephone and internet `2.280`, office supplies and
  specialist literature `2.229`, the proprietor's hotel and incidental travel costs `2.221`, the travel costs of
  employees `2.120` (with the staff), the proprietor's meals away `2.171`, entertainment `2.165`/`2.175`, gifts
  `2.164`/`2.174`, vehicle costs `2.144` to `2.147`, rooms `2.150`/`2.151`, residual book values of assets disposed of
  `2.135` – also those of a sale at a gain, which the SKR keep among income –, the proceeds of fixed assets sold
  `1.102`, before the tax code (`accounts_first`), the cost of current assets of § 4 Abs. 3 Satz 4 EStG when the proceeds come in `2.100`, the formation of
  reserves in section 4. The proceeds of an asset sold at a loss, which the SKR keep on an account of expense, are
  income of line 19 (`1.102`, credit side).
- **Left out** (`excluded`): what a set of books determining its profit on a cash basis does not have – imputed costs
  and their offset, provisions, value adjustments and write-downs of receivables, current and financial assets,
  losses on receivables that never counted as income – and the part of commuting costs that is not deductible.
  Commuting (lines 73 and 74): the actual costs leave the vehicle costs by the credit account (`2.142`), the flat
  rate comes back as deductible (`2.176`).
- **OPEN:** the account-by-account review by tax advisers; the share of maintenance in line 43 (`2.153`), which a
  mapping of one field per account cannot fill.
- The form of 2026 has the Kennzahlen of 2025; it adds one line without a Kennzahl of its own – a reserve
  for the valuation of animals, carried over from the Anlage LuF – and the lines after it move down by one, so the
  mapping of 2026 is that of 2025.
- **Remaining terms** (§ 268 Abs. 4 and 5 HGB,
  [gesetze-im-internet.de](https://www.gesetze-im-internet.de/hgb/__268.html)): the balance sheet notes for each
  position of receivables the amount with a remaining term of more than one year, for each position of liabilities
  the amounts of up to and of more than one year. They follow from the attribute `term` of the accounts (part 0004),
  own or inherited: per position, the amounts of `up-to-1-year`, of more than one year (`over-1-year`,
  `1-to-5-years`, `over-5-years`), of those of more than five years – which the notes to the accounts want, § 285
  Nr. 1 Buchstabe a HGB –, and the amount on accounts without a term, which whoever draws up the balance sheet has
  to divide. The accounts of the SKR that name a remaining term carry it in the chart of version 0.1.
- Every account of the harmonised chart 0.1 that is an asset, a liability or equity has a position of § 266; every
  account of income or expense one of § 275 Abs. 2; every account of expense a line of the Anlage EÜR, or is left
  out of it.

### The E-Bilanz

The balance sheet and the profit and loss account a business transmits under § 5b EStG follow the taxonomy the BMF
publishes as the prescribed data set: version 6.10 of 1 April 2026, for financial years beginning after 31 December
2026 and admissible for 2026 (BMF letter of 8 June 2026, IV C 6 - S 2133-b/00067/002/023,
[eSteuer](https://www.esteuer.de)). Its positions are finer than the HGB's: many must be stated – **Mussfelder** – and
where the books cannot tell, an amount goes to a **catch-all position** ("nicht zuordenbar") instead.

| Report | File |
|---|---|
| Balance sheet, taxonomy 6.10 (`de-gaap-ci`, `bs.…`) | [`de-ebilanz-bs-6.10.json`](data/reports/de-ebilanz-bs-6.10.json) |
| Profit and loss account by nature of expense, taxonomy 6.10 (`is.…`) | [`de-ebilanz-is-gkv-6.10.json`](data/reports/de-ebilanz-is-gkv-6.10.json) |

- **Positions** are the element identifiers of the taxonomy without their prefix `de-gaap-ci_`:
  `bs.ass.currAss.cashEquiv.cash` is the cash in hand.
- **Derived from the HGB:** every account takes the element the taxonomy refers to its HGB position, and – where that
  element has Mussfelder below it – the catch-all position below it; where the chart tells more, the Mussfeld itself
  (cash, bank, liabilities to and receivables from shareholders, to employees, from taxes and social security).
- **Sales by VAT:** net sales fall into the gross sales by their tax code – standard and reduced rate, zero rate,
  exempt by their provision, § 13b, not taxable –, sales without a tax code into the catch-all position. Services
  bought fall by their input tax: deductible, under § 13b, not deductible. A tax rule applies here only `within` the
  position named (below).
- **`mandatory`** lists the Mussfelder and Summenmussfelder that apply to every legal form; a report states each of
  them, empty (NIL) where the books have no amount – never 0. **`mandatory_by_form`** adds those the taxonomy
  requires of one group of legal forms only – sole proprietors, partnerships, corporations (its properties
  `legalFormEU`, `legalFormPG`, `legalFormKSt`) –, and **`legal_forms`** names the codes of `legal_form` (part 0008)
  of each group. An owner that is a person, not an organisation, is a sole proprietor. Both lists leave out what the
  taxonomy does not permit in a commercial balance sheet (`notPermittedFor` *handelsrechtlich* – positions of the
  tax balance sheet alone) and, for the profit and loss account, the branch by function of expense.
- **Reconciliation** (Überleitungsrechnung, § 5b Abs. 1 Satz 2 EStG, § 60 Abs. 2 EStDV): a business that transmits
  its commercial balance sheet transmits with it, per position, how the tax balance sheet differs. It follows from
  the bookings with `basis` (part 0001): the positions of the tax balance sheet less those of the commercial one.
  The reason of each difference is the text of its bookings; which elements of the taxonomy carry it is OPEN.
- **Master data** (module GCD, [`de-gcd`](https://www.esteuer.de)): its Mussfelder are written by the implementation
  that writes the XBRL instance. What the books hold gives: the name, legal form and address of the owner
  (`genInfo.company.id.name`, `legalStatus`, `location.*`, part 0008); its tax number (`idNo.type.companyId.ST13`,
  scheme `de-steuernummer`) and its business identification number (`STWID`, OPEN: no scheme yet); the financial year
  and the previous one (`genInfo.report.period.*`, from the configuration); for a partnership its partners
  (`genInfo.company.id.shareholder.*`: name, tax number, the share – from the roles `partner` and their shares). What
  the books do not hold – the industry (`business`), the classification of income, the status and kind of the report,
  its elements – whoever files states.

- **Capital accounts of partners** (Kapitalkontenentwicklung, mandatory for partnerships – `legalFormPG` – in HGB
  taxonomy 6.10 of 1 April 2026, BMF letter of 8 June 2026, IV C 6 - S 2133-b/00067/002/023, for financial years from
  2027, accepted for 2026): an account opened in the books for a partner carries the attributes `partner` (the
  partner's identity, which is the Gesellschafterschlüssel of `genInfo.company.id.shareholder.id`), `liability`
  (`unlimited` – Vollhafter – or `limited` – Teilhafter) and `capital`, its kind as the taxonomy names it below
  `table.kke.allKindsOfEquityAccounts.unlimitedPartners` or `.limitedPartners`: `FK` fixed capital, `VK` variable
  capital, `VVK` losses carried, `DaEK` loans with the character of equity, `VkE`, `nVgV`, `nVgE`, … .
  `EventSet::capital_accounts` gives per partner and account, in the tax balance sheet, the elements below
  `table.kke.sumEquityAccounts.sumYearEnd`: `begin`, `deposits`, `withdrawals`, `incomeShare`, `capitalMovements`
  and `sumYearEnd` (`capital_account_fields`: `<partner>/<branch>.<kind>/<element>`). A booking only between capital
  accounts moves capital; any other credit is a deposit, any other debit a withdrawal. Each partner's share of the
  result – of the year, and of the years before for the beginning – goes to the variable capital, by the shares
  whoever files states (the profit division key, `ProfitDivideKey` of the GCD). The ends add up to the equity, as the
  taxonomy checks. The commercial values and the differences (`dim_comBal`, `dim_diffComToTaxBal`), the accounts of
  debt capital (`table.kke.debtCreditAccounts`) and `capAdjust6bRes` and `capitalAdjustmentOther` are OPEN.

Two members of a report mapping serve the E-Bilanz:

| Member | Content |
|---|---|
| `taxes[].within` | the rule applies only to postings on accounts whose position is this one or one below it (written with it and a dot); without it, to every posting with the code |
| `mandatory` | positions a report states even without an amount, as empty |
| `legal_forms` | group → the codes of legal forms in it |
| `mandatory_by_form` | group → positions its reports state as well, as empty without an amount |

### The recapitulative statement

A business that supplies goods to, or services under § 3a Abs. 2 UStG for, businesses in other member states
reports them per customer to the Bundeszentralamt für Steuern: the Zusammenfassende Meldung
([§ 18a UStG](https://www.gesetze-im-internet.de/ustg_1980/__18a.html)), for each customer the VAT identification
number its other member state gave it and the sum of the assessment bases (Abs. 7). It is a report per customer
(above) of the mapping [`de-zm-2026.json`](data/reports/de-zm-2026.json):

| Tax code | `base` | What is reported (§ 18a Abs. 7 UStG) |
|---|---|---|
| `de-out-ig-supply` | `L` | intra-Community supplies of goods (Nr. 1) |
| `de-out-eu-service` | `S` | services whose recipient owes the VAT in its member state (Nr. 3) |
| `de-out-triangular` | `D` | supplies in an intra-Community triangular transaction, § 25b Abs. 2 (Nr. 4) |

- **Periods:** a calendar month for supplies of goods; a calendar quarter where these have not exceeded 50,000 euros
  in the current or any of the four preceding quarters, and for services (Abs. 1 and 2); a calendar year after an
  exemption from advance returns, under the conditions of Abs. 9. Which period applies is the filer's: the report
  takes any period.
- **Not for small businesses** (Abs. 4): books whose configuration has `vat.scheme` `de-small-business` (part 0008)
  file none.
- **Which period a supply belongs to** (Abs. 8): goods to the period in which the invoice is issued, at the latest the
  one in which the month after the supply ends; services and triangular transactions to the period in which they
  were supplied. The report takes the booking's date; booking an invoice on its date and a service in the period it
  was supplied meets both.
- **Changes of the assessment base** (§ 17 UStG, applied by Abs. 7) – a credit note, a reversal – count in the period
  in which they are booked; correcting a statement already filed (Abs. 10) is a filing that `corrects` it (part 0007).
- **Names** of the three kinds stand in the translation data under `de-zm/L`, `de-zm/S` and `de-zm/D`.

## Open points

- Review of the German mappings by tax advisers; until then they are drafts.
- The profit and loss account by function of expense (§ 275 Abs. 3), which needs costs by function, not by account.
- Further notes the HGB requires on positions ("davon" items such as § 268 Abs. 5 Satz 2 and § 266 Abs. 3 C. 8 HGB:
  tax and social security liabilities), and remaining terms of balances on accounts without a term.
- The Anlage EÜR: business entertainment is split into its deductible and non-deductible part on two accounts by
  whoever books (§ 4 Abs. 5 Satz 1 Nr. 2 EStG); filing the Anlage AVEÜR (part 0011) together with it.
- The E-Bilanz: the commercial values of the capital accounts per partner and their debt capital, the elements of the
  reconciliation (tuples `hbst.transfer`, which carry no reason), the split of reductions of sales by VAT, the other modules of the taxonomy (notes,
  appropriation of profits), and writing the XBRL instance – which ERiC transmits (part 0007). Names of the
  positions stay with the taxonomy until the conditions for reusing it (© XBRL Deutschland e.V.) are clarified.
- The recapitulative statement: whether `L`, `S` and `D` are the codes of the official data set (OPEN – the
  adapter translates them); whether amounts are stated in whole euros; transfers of own goods (§ 6a Abs. 2 UStG) and
  call-off stock (§ 6b UStG), which have no tax code yet. Supplies of new vehicles to buyers without a VAT
  identification number carry `de-out-ig-new-vehicle` and are not reported (§ 18a Abs. 6 Nr. 1).
