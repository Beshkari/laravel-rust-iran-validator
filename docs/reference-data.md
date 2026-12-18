# Reference data

The crate bundles two offline snapshots. The version and review date are
available as `BANK_DATASET` and `MOBILE_DATASET` in the `registry` module.

| Dataset | Version | Sources reviewed | Bundled data |
|---|---|---|---|
| Iranian bank identifiers | 1.0.0 | 2026-12-18 | [Bank records](../src/registry/bank_data.rs) |
| Iranian mobile ranges and operator attributions | 1.0.0 | 2026-12-18 | [Numbering and assignment records](../src/registry/operator_data.rs) |

## Bank identifiers

The base identifier table adapts the MIT-licensed `banks_code.py` data from
`persian-tools` 0.0.11. The source archive's SHA-256 is
`43995289687f1e686847333c77435a3e33722765b79ebfbf75155cf487bfb5c3`.
The card prefixes `502910`, `507677`, and `636795` were added from the
MIT-licensed `@persian-tools/persian-tools` 4.0.4 distribution
(revision `7b25b04b92bc08dae41e16588ffb0feef012ce96`, SHA-512
`7467322855c56160d973a32d92fa587d9dd1614a7b4211ffd6ee93829bfb198eb3c6346c1a6649f4d387fcdc663baf8111d7ea073082f5e80b83a5edf6166537`).
The table contains names and assignments. The crate implements its own
lookup and validation logic. [Python package and archive](https://pypi.org/project/persian-tools/0.0.11/#files)
and [JavaScript package metadata](https://registry.npmjs.org/@persian-tools/persian-tools/4.0.4).

Institution names and status were reconciled with Shaparak's Aban 1405
payment report. Here `Active` means the report identifies the institution
separately. It does not certify individual identifiers as live. Historical
records retain the former issuer. The snapshot links Ansar, Ghavamin,
Hekmat Iranian, Kosar and Mehr Eqtesad to Sepah, and Noor and Ayandeh to
Melli, based on the reported transfers. Tosee is marked historical
without an identified successor. [Shaparak Aban 1405 report, chapter 5](https://files.irdatahub.com/CBI/SHAPARAK/1405/SHAPARAK-1405-08.pdf#page=103),
[Sepah annual report](https://banksepah.it/documentazione_idc/Bilancio_sede_Tehran_2019_2020_1675678356.pdf#page=90),
and [Tosee dissolution report](https://www.pishkhan.com/Archive/1402/07/14020710/AbrarEghtesadi659811497114495548118355.pdf#page=3).

All bundled IIN assignments are six digits. The lookup also accepts an
eight-digit prefix and selects the longest available match. A match to
six digits only establishes the association in this snapshot. Sheba
institution codes occupy the first three digits of the BBAN, immediately
after `IR` and the two check digits. Unknown or absent identifiers return
`None`. Use the separate validators for check digits and use official sources
for payment routing and live account or card status. [Iranian IBAN structure](https://ibanguardian.com/iban/ir/).

## Mobile ranges and original operators

The mobile plan is the CRA communication of 24 August 2026, published
by the ITU on 1 October. Both validation and registry lookup use its
mobile prefixes. The plan generally identifies the service type.
Original operator names are based on separately documented
assignments. [CRA national numbering plan](https://www.itu.int/dms_pub/itu-t/oth/02/02/T02020000660035PDFE.pdf).

| Prefixes (national significant digits) | Attribution evidence |
|---|---|
| `91`, `990`, `920`–`922`, `901`–`903`, `930`, `933`, `935`–`939` | [CRA 2015 plan with operator names](https://www.itu.int/dms_pub/itu-t/opb/sp/T-SP-OB.1083-2015-OAS-PDF-E.pdf#page=8) |
| `991`–`994`, `923` | [Published Iranian operator prefix review](https://gooyatech.com/pish-shomare-mci-irancell-rightel/) and [RighTel 0923 coverage](https://gooyatech.com/pish-shomare-0923-rightel/) |
| `900`, `904`–`905` | [Irancell launch statement reproduced by ITResan](https://itresan.com/359901/%D9%BE%DB%8C%D8%B4-%D8%B4%D9%85%D8%A7%D8%B1%D9%87-0900-%D8%AA%D9%88%D8%B3%D8%B7-%D8%A7%DB%8C%D8%B1%D8%A7%D9%86%D8%B3%D9%84-%D8%B9%D8%B1%D8%B6%D9%87-%D8%B4%D8%AF/) and [Digiato prefix review](https://digiato.com/iran-technology-news/prefix-of-irancell-numbers) |
| `931`, `932`, `934` | Historical regional or legacy attributions. [CRA 2015 plan](https://www.itu.int/dms_pub/itu-t/opb/sp/T-SP-OB.1083-2015-OAS-PDF-E.pdf#page=9) and [regional operator review](https://gooyatech.com/pish-shomare-mci-irancell-rightel/) |
| `9981`, `9982` | [Shatel launch coverage](https://www.tasnimnews.ir/fa/news/1396/06/15/1512501/%D8%B3%DB%8C%D9%85-%DA%A9%D8%A7%D8%B1%D8%AA-%D8%AC%D8%AF%DB%8C%D8%AF-%D8%A8%D8%A7-%D9%BE%DB%8C%D8%B4-%D8%B4%D9%85%D8%A7%D8%B1%D9%87-0998-%D8%A2%D9%85%D8%AF) and [cross-checked Shatel ranges](https://enaloo.com/apps/rtly-kit/docs/upgrade/) |
| `9991` | [Aptel launch announcement](https://mail.forsatnet.ir/images/pdf/13960323_all.pdf#page=15) |

The longest documented assignment wins. A plan match without reliable
attribution produces a mobile allocation with an unknown original operator.
No match is returned for prefixes outside the plan. A historical attribution
does not attest continued service under the original brand. Number
portability lets subscribers retain their number when switching providers,
so the registry cannot identify the current serving operator. [ITU
portability study](https://www.itu.int/en/itu-d/technology/documents/feasibitlitystudies/ecofeasibilitystudy.pdf#page=108)
and [commercial launch report](https://www.samenacouncil.org/samena_trends/files/SAMENA_Trends_August_2016.pdf#page=29).

## Redistribution and updates

Both packaged bank sources include MIT notices. The redistributed identifiers
are accompanied by the [Python notice](../licenses/persian-tools-python-MIT.txt)
and the [JavaScript notice](../licenses/persian-tools-js-MIT.txt). The other
publications are citations for individual factual names, ranges, and status
changes. Their documents, graphics, explanatory prose, and proprietary or
commercial routing databases are outside the bundled data.

1. Review the current CRA national plan and operator allocation evidence,
   or the latest Shaparak report and a suitably licensed bank identifier
   source. Record the URL, publication or package version, and review date.
2. Verify changed assignments individually. Track mergers or withdrawals
   as historical records when attribution remains documented. Keep uncertain
   or conflicting allocations unknown until supported by reliable evidence.
3. Edit the corresponding Rust table and update its `DatasetVersion`.
   Increment the affected dataset version when mappings or coverage change
   and document the change in the changelog.
4. Run formatting, Clippy, both test suites, and rustdoc. The registry tests
   check for duplicate identifiers, valid successor links, valid prefix
   coverage, and representative current, unknown and historical cases.

Runtime validation and lookup do not fetch or refresh these tables.
