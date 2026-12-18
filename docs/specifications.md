# Validation specifications

The library performs offline structural checks. A successful result says that
the input matches the format and any checks below. It provides no evidence of
identity, ownership, assignment, account status, or postal deliverability.

The raw UTF-8 limit is 256 bytes for validation and registry lookups,
including whitespace and separators. This limit is applied before Unicode
trimming. Each validator also applies its own canonical length and format.

## Code Melli

A personal national ID contains ten decimal digits. Multiply the first nine
digits by weights 10 through 2, from left to right, and sum the products.
Let `r` be the remainder modulo 11. The last digit must be `r` for `r < 2`,
or `11 - r` otherwise. The validator rejects all-equal placeholders and
requires the submitted digits to include any leading zeros. It does not look
up civil registration prefixes. The checksum is documented in independent
implementations. [Iran Kod-e Melli](https://docs.rs/iran-kod-e-melli/latest/iran_kod_e_melli/)
and [Persian Tools](https://persian-tools.js.org/functions/verifyIranianNationalId.html).

## Mobile

The Communications Regulatory Authority assigns Iran country code `98`,
national trunk prefix `0`, and international access prefix `00`. Its listed
mobile ranges have a ten-digit national significant number. This library
uses the prefixes marked as mobile in the plan published on 2026-10-01.
It accepts the national significant number alone, a domestic number with
`0`, and international forms with `+98`, `0098`, or bare `98`.
Canonical output is `+98` followed by the ten national digits. Mobile
numbers have no check digit. The prefix table is a versioned snapshot.
[Iran national numbering plan, CRA via ITU](https://www.itu.int/dms_pub/itu-t/oth/02/02/T02020000660035PDFE.pdf).
The [operator registry](reference-data.md) provides original operator
attributions for documented ranges. It cannot resolve number portability.

## Bank card

Iranian bank card numbers have 16 digits. Apply Luhn by doubling every second
digit from the right, starting with the second-to-last digit, and subtract
9 from doubled values above 9. The resulting sum must be divisible by 10.
An all-zero placeholder is rejected. This check uses the shared card-number
checksum, so it cannot establish that the issuer is Iranian. The
[bank registry](reference-data.md) provides a separate offline prefix lookup.
[Iranian format and Luhn](https://pkg.go.dev/github.com/amiranmanesh/go-persian-tools/bank)
and [ISO/IEC 7812-1](https://www.iso.org/standard/70484.html).

## IBAN (Sheba)

Sheba is `IR`, two decimal check digits, and a 22-digit domestic account
component. Check digits must be in `02..=98`. For ISO/IEC 7064 MOD 97-10,
move the first four characters to the end and expand `I` to `18` and `R`
to `27`. The expanded decimal number must have remainder 1 modulo 97.
The implementation accumulates the remainder one digit at a time. Bank
identifier assignment and domestic account rules are outside this check.
[Iranian IBAN format](https://ibanguardian.com/iban/ir/) and
[ISO 13616-1, Annex A](https://cdn.standards.iteh.ai/samples/41031/fb8c16a448b64aea99fc2868c8645b6a/ISO-13616-1-2007.pdf#page=9).

## Postal code

The Universal Postal Union describes ten digits, with five routing digits
followed by a five-digit identification code. The published format
describes no check digit. The validator checks the shape and preserves every
digit. It does not enforce undocumented digit restrictions or query address
assignments. [Universal Postal Union, Iran addressing sheet](https://www.upu.int/UPU/media/upu/PostalEntitiesFiles/addressingUnit/irnEn.pdf).

## Legal entity national ID

The State Organization for Registration of Deeds and Properties describes an
11-digit national ID assigned to a legal entity. The Cabinet's registry
regulation defines assignment and use. Company registration numbers are a
separate identifier. [Registry spokesperson's explanation](https://s4.soumashop.ir/news/6981200/%D9%82%D9%88%DB%8C%D8%AF%D9%84-%D8%B4%D9%86%D8%A7%D8%B3%D9%87-%D9%85%D9%84%DB%8C-%DB%B1%DB%B1-%D8%B1%D9%82%D9%85%DB%8C-%D8%A8%D8%B1%D8%A7%DB%8C-%D8%AA%D9%85%D8%A7%D9%85-%D8%A7%D8%B4%D8%AE%D8%A7%D8%B5-%D8%AD%D9%82%D9%88%D9%82%DB%8C-%D8%A7%D9%84%D8%B2%D8%A7%D9%85%DB%8C-%D8%A7%D8%B3%D8%AA)
and [Cabinet regulation](https://acco.ir/15733).

The checksum follows independently documented implementations of the same
algorithm. Add the tenth digit plus 2 to each of the first ten digits. Weight
the results by `29, 27, 23, 19, 17` repeated twice and sum them. The last digit
must match the sum modulo 11, with remainder 10 represented by 0. The cited
official material establishes the identifier and its length. The arithmetic
is documented in technical sources. The validator rejects all-equal
placeholders and does not check registry office codes or registration status.
[Checksum implementation and empirical checks](https://pypi.org/project/fa-redact/)
and [Persian Tools source-linked reference](https://persian-tools.js.org/functions/verifyIranianLegalId.html).

## Economic identification code

Article 6 of the tax registration regulation treats the legal entity national
ID as the economic code for most legal entities. Tax Administration notice 36
documents current electronic invoicing formats and identifies the obsolete
12-digit code. This crate recognizes the old format for historical data.
[Article 6 of the tax registration regulation](https://intatsp.ir/wp-content/uploads/2024/12/%D8%A2%D8%A6%DB%8C%D9%86-%D9%86%D8%A7%D9%85%D9%87-169-%D9%85%D8%B1%D8%AF%D8%A7%D8%AF-1401-1.pdf#page=1)
and [Tax Administration notice 36 and format table, reproduced from Iran Tax Media](https://www.karandishpooya.ir/index.php/world-news/1292-%D8%B3%D8%A7%D8%B2%D9%85%D8%A7%D9%86-%D8%A7%D9%85%D9%88%D8%B1-%D9%85%D8%A7%D9%84%DB%8C%D8%A7%D8%AA%DB%8C-%DA%A9%D8%B4%D9%88%D8%B1-%D8%A7%D8%B9%D9%84%D8%A7%D9%85-%DA%A9%D8%B1%D8%AF%D8%9B-%D9%84%D8%B2%D9%88%D9%85-%D8%A7%D8%B3%D8%AA%D9%81%D8%A7%D8%AF%D9%87-%D8%A7%D8%B2-%D8%B4%D9%85%D8%A7%D8%B1%D9%87-%D8%A7%D9%82%D8%AA%D8%B5%D8%A7%D8%AF%DB%8C-%D8%AC%D8%AF%DB%8C%D8%AF-%D8%AF%D8%B1-%D8%B5%D8%AF%D9%88%D8%B1-%D8%B5%D9%88%D8%B1%D8%AA%D8%AD%D8%B3%D8%A7%D8%A8-%D9%88-%D8%AB%D8%A8%D8%AA-%D8%AF%D8%B1-%D8%B3%D8%A7%D9%85%D8%A7%D9%86%D9%87-%D9%85%D9%88%D8%AF%DB%8C%D8%A7%D9%86).

| Category | Offline checks |
|---|---|
| Legal entity | 11 digits and the legal entity national ID checksum |
| Iranian individual | Personal national ID (10 digits with its checksum) followed by a four-digit case serial starting at `0001` |
| Civil partnership | 11 digits, with the all-zero placeholder rejected |
| Foreign national | 12-digit foreign identifier followed by a two-digit case serial starting at `01`. The all-zero identifier is rejected |
| Legacy | 12 digits, with the all-zero placeholder rejected |

Default validation uses legal entity, legacy, and Iranian individual rules
for 11, 12, and 14 digits respectively. Civil partnership and foreign national
formats require an explicit category because they share lengths with other
formats. The published table supplies no checksum for the economic code as a
whole, for its case suffixes, or for legacy or partnership identifiers.
The crate checks the documented shape and supported embedded national ID
checksums. A stand-alone personal national ID, the reported older 13-digit
individual layout, and invoice or tax-memory identifiers are outside the
supported economic-code formats. Tax registration, assignment and eligibility
for invoicing require official verification.

## Landline

The current CRA plan lists geographic area codes and specific non-geographic
prefixes classified as fixed phone, including fiber and fixed wireless. This
validator covers full ten-digit national numbers in those ranges. The plan
also lists some shorter fixed entries. Short codes, local numbers without an
area code, and extensions are outside this full-number rule.
[Iran national numbering plan, CRA via ITU](https://www.itu.int/dms_pub/itu-t/oth/02/02/T02020000660035PDFE.pdf).

Like the mobile rule, landline accepts domestic `0`, `+98`, `0098`, bare
`98`, and the national significant number without a dialing prefix. Single
ASCII spaces or hyphens between digits are allowed. The documented July 2005
Tehran migration is also supported. For a nine-digit national number
consisting of area `21` and a seven-digit subscriber number starting with
`2` through `8`, duplicate the first subscriber digit. For example,
`021 234 0000` becomes `+982122340000`. Other retired area codes and migrations
are outside the rule. Canonicalization yields a structural E.164 representation
and does not guarantee current assignment or international reachability.
Landlines have no check digit. [Tehran migration notice, CRA via ITU](https://www.itu.int/dms_pub/itu-t/opb/sp/T-SP-OB.841-2005-OAS-PDF-E.pdf#page=13).

## Passport number

Norwegian Landinfo documents the current ordinary passport number as one
Latin letter followed by eight digits. The Danish Refugee Appeals Board's
2002-version specimen documents a historical `D` followed by seven digits.
The library accepts that legacy shape alongside the current format. It
uppercases the ASCII letter, preserves all digits, and accepts compact input.
An eight-digit display without its Latin letter, unverified legacy series,
and full machine-readable zone (MRZ) input are unsupported. Diplomatic and
service passport series are not separately certified by these checks.
[Norwegian Landinfo report, section 4.1](https://www.ecoi.net/en/file/local/2044494/Iran-Passports-ID-and-civil-status-documnents-05012021.pdf#page=27)
and [Danish Refugee Appeals Board report, ordinary passport specimens](https://fln.dk/media/3qlncd2e/iran1072.pdf).

The printed number is checked for format only. ICAO's document-number check
digit is a separate field in the MRZ; it is not part of the printed passport
number. The validator cannot confirm the document's authenticity, validity,
or holder. [ICAO Doc 9303 Part 4](https://www.icao.int/publications/Documents/9303_p4_cons_en.pdf).
