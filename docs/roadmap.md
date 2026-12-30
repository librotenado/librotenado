---
title: What is planned
nav_order: 5
---

# What is planned

What librotenado can do today is in the [specification](https://librotenado.dev/spec/) and, release by release, in the
[changelog](https://github.com/librotenado/librotenado/blob/main/CHANGELOG.md). Why it exists and what it wants to become is
in the [whitepaper](https://github.com/librotenado/whitepaper). Between the two lies this list. It has no dates, and its
order is not a promise. The open points of each part are at its end.

| Part | What is meant |
|---|---|
| **Review of the German mappings** | charts, reports and tax codes checked by tax advisers – before the first stable release. |
| **An adapter for Germany** | filings submitted through ELSTER ([0007](https://librotenado.dev/spec/0007-filings.html)). OPEN: the conditions for using ERiC with free software. |
| **Foreign currencies** | revaluation at the end of a period. |
| **One person, several activities** | several businesses, a freelance practice and a salary as managing director of a company, all of one person: a result for each activity; one VAT return for everything the person does independently ([§ 2 (1) UStG](https://www.gesetze-im-internet.de/ustg_1980/__2.html)); trade tax for each business ([§ 2 (1) GewStG](https://www.gesetze-im-internet.de/gewstg/__2.html)) and none for the freelance practice; one income tax from all profits and the salary ([§ 2 (1) EStG](https://www.gesetze-im-internet.de/estg/__2.html)); and reports joined across owners as the person chooses. The company stays an owner of its own, with its own returns. Today a report ([0009](https://librotenado.dev/spec/0009-reports.html)) and the income tax ([0012](https://librotenado.dev/spec/0012-taxes-on-profit.html)) take the books of one owner, and the person states the rest. OPEN: how supplies between the activities of one person are recorded; how the salary gets from the company's books into the person's. |
| **SAF-T** | a translation with its test suite. |
| **National e-invoicing systems** | SdI, KSeF, VERI\*FACTU and the French system. |
| **More countries** | Austria and Switzerland first, then others. |
| **The list of countries** | which formats are mandatory where, from when and for whom, each with its source (below). |
| **Other languages** | bindings to the library. OPEN: which first. |

## Countries

A first list, from the pages of the authorities, retrieved on 2026-12-29 and 2026-12-30. It is not complete.

| Country | What | Source |
|---|---|---|
| EU | cross-border business transactions reported digitally from 1 July 2030; national systems aligned by 1 January 2035 | [European Commission, ViDA](https://taxation-customs.ec.europa.eu/taxation/vat/vat-digital-age-vida_en) |
| France | receiving e-invoices from 1 September 2026 for all, issuing from then for large and mid-sized businesses, from 1 September 2027 for small ones | [Service Public](https://entreprendre.service-public.gouv.fr/actualites/A15683) |
| Germany | structured e-invoices since 1 January 2025; other invoices may still be issued until the end of 2026, with a turnover of up to 800,000 euros until the end of 2027 | [BMF](https://www.bundesfinanzministerium.de/Content/DE/FAQ/e-rechnung.html) |
| Italy | e-invoices between residents since 1 January 2019 | [Agenzia delle Entrate](https://www.agenziaentrate.gov.it/portale/web/guest/aree-tematiche/fatturazione-elettronica/guida-fatturazione-elettronica/la-fattura-elettronica) |
| Norway | SAF-T Financial for periods from 1 January 2020, handed over in an audit | [Skatteetaten](https://www.skatteetaten.no/en/business-and-organisation/start-and-run/best-practices-accounting-and-cash-register-systems/saf-t-financial/) |
| Poland | KSeF: receiving from 1 February 2026; issuing from then with sales above 200 million zloty in 2024, from 1 April 2026 for others, with exceptions until the end of 2026 | [Ministry of Finance](https://ksef.podatki.gov.pl/informacje-ogolne-ksef-20/zakres-obowiazkowego-ksef/) |
| Spain | VERI\*FACTU: chained records of invoices; from 1 January 2027 for those subject to corporation tax, from 1 July 2027 for all others in its scope (page of 30 April 2026) | [Agencia Tributaria](https://sede.agenciatributaria.gob.es/Sede/ayuda/manuales-videos-folletos/manuales-practicos/folleto-actividades-economicas/5-impuesto-sobre-valor-anadido/5_12-veri-factu.html), [Real Decreto 1007/2023](https://www.boe.es/diario_boe/txt.php?id=BOE-A-2023-24840) |

France's chart of accounts binds in this way: an entity draws up its own in conformity with that of article 1121-1, whose
accounts in italics are optional, and may subdivide accounts as needed (articles 1011-5 and 1131-1 of the
[PCG](https://www.anc.gouv.fr/files/anc/files/1_Normes_fran%C3%A7aises/Plans%20comptables/2026/PCG--1er-janvier-2026.pdf)).

## Open

- **Belgium:** the scope of its minimum chart of accounts (royal decree of 21 October 2018).
- **Charts:** which national charts may be published with the specification.
- **Test data:** the licence of the official examples of each authority.
- **What is lost** when books move between programs: no reliable figures are known.
