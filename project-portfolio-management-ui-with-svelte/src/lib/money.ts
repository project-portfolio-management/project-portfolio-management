// The one money formatter and parser (spec 02-scope §2.0, WW-1.3; UI spec "Money"). Amounts are integer
// minor units plus an ISO 4217 code, exactly as the API sends and takes them. There is no default currency:
// a caller always passes the one the record carries.
//
// The exponent (0 for JPY, 2 for EUR, 3 for KWD, 4 for CLF) comes from the ISO 4217 table below, the same
// table as the service's `src/currency.rs` (tests/unit/money.test.ts reads that file and holds the two
// equal); `Intl` is only the fallback for a code the table does not hold, and 2 when neither knows it.
// `Intl` takes its digits from CLDR, which differs from ISO 4217 for 16 codes (AFN, ALL, COP, HUF, IDR,
// IQD, IRR, KPW, LAK, LBP, MGA, MMK, PKR, SOS, SYP, YER: CLDR shows 0 places, ISO 4217 has 2, or 3 for
// IQD). Taking the exponent from `Intl` stored a forint amount at a hundredth of what the service reads.
// Formatting sets `minimumFractionDigits` and `maximumFractionDigits` to the same exponent, so what is
// shown, what is typed and what is stored agree.
//
// THE FAMILY'S THREE money.ts FILES SHARE THIS RULE and should change together: this file, the contact
// relationship management UI's `src/lib/money.ts` (CRM commit 37ef205) and the workforce planning
// management UI's `src/lib/money.ts` (WPM-T373, WPM-T376). There is no shared package (the family
// copy-adapts between front-ends); copy a fix to the other two.

import { i18n } from "./i18n.svelte.js";

/** The reader's locale: the one in the URL. */
export function currentLocale(): string {
  return i18n.locale;
}

/**
 * ISO 4217 minor-unit exponents: the active codes, exactly as in the service's `src/currency.rs` (a unit
 * test compares the two). Funds and metals with no minor unit are left out.
 */
// prettier-ignore
export const MINOR_UNITS: Readonly<Record<string, number>> = {
  AED: 2, AFN: 2, ALL: 2, AMD: 2, ANG: 2, AOA: 2, ARS: 2, AUD: 2,
  AWG: 2, AZN: 2, BAM: 2, BBD: 2, BDT: 2, BGN: 2, BHD: 3, BIF: 0,
  BMD: 2, BND: 2, BOB: 2, BRL: 2, BSD: 2, BTN: 2, BWP: 2, BYN: 2,
  BZD: 2, CAD: 2, CDF: 2, CHF: 2, CLF: 4, CLP: 0, CNY: 2, COP: 2,
  CRC: 2, CUP: 2, CVE: 2, CZK: 2, DJF: 0, DKK: 2, DOP: 2, DZD: 2,
  EGP: 2, ERN: 2, ETB: 2, EUR: 2, FJD: 2, FKP: 2, GBP: 2, GEL: 2,
  GHS: 2, GIP: 2, GMD: 2, GNF: 0, GTQ: 2, GYD: 2, HKD: 2, HNL: 2,
  HTG: 2, HUF: 2, IDR: 2, ILS: 2, INR: 2, IQD: 3, IRR: 2, ISK: 0,
  JMD: 2, JOD: 3, JPY: 0, KES: 2, KGS: 2, KHR: 2, KMF: 0, KPW: 2,
  KRW: 0, KWD: 3, KYD: 2, KZT: 2, LAK: 2, LBP: 2, LKR: 2, LRD: 2,
  LSL: 2, LYD: 3, MAD: 2, MDL: 2, MGA: 2, MKD: 2, MMK: 2, MNT: 2,
  MOP: 2, MRU: 2, MUR: 2, MVR: 2, MWK: 2, MXN: 2, MYR: 2, MZN: 2,
  NAD: 2, NGN: 2, NIO: 2, NOK: 2, NPR: 2, NZD: 2, OMR: 3, PAB: 2,
  PEN: 2, PGK: 2, PHP: 2, PKR: 2, PLN: 2, PYG: 0, QAR: 2, RON: 2,
  RSD: 2, RUB: 2, RWF: 0, SAR: 2, SBD: 2, SCR: 2, SDG: 2, SEK: 2,
  SGD: 2, SHP: 2, SLE: 2, SOS: 2, SRD: 2, SSP: 2, STN: 2, SVC: 2,
  SYP: 2, SZL: 2, THB: 2, TJS: 2, TMT: 2, TND: 3, TOP: 2, TRY: 2,
  TTD: 2, TWD: 2, TZS: 2, UAH: 2, UGX: 0, USD: 2, UYI: 0, UYU: 2,
  UYW: 4, UZS: 2, VED: 2, VES: 2, VND: 0, VUV: 0, WST: 2, XAF: 0,
  XCD: 2, XCG: 2, XOF: 0, XPF: 0, YER: 2, ZAR: 2, ZMW: 2, ZWG: 2,
};

/**
 * Minor-unit exponent of `currency`: the ISO 4217 table's; for a code it does not hold, what `Intl` says
 * in `locale`; 2 when neither knows the code.
 */
export function exponentOf(
  currency: string,
  locale: string = currentLocale(),
): number {
  const iso = MINOR_UNITS[currency.toUpperCase()];
  if (iso !== undefined) return iso;
  try {
    return (
      new Intl.NumberFormat(locale, {
        style: "currency",
        currency,
      }).resolvedOptions().maximumFractionDigits ?? 2
    );
  } catch {
    return 2;
  }
}

/** Give Intl the exact decimal value, including the last cent of a large safe integer. */
function majorUnits(
  minor: number,
  e: number,
): number | Intl.StringNumericLiteral {
  if (!Number.isSafeInteger(minor) || !e) return minor / 10 ** e;
  const digits = String(Math.abs(minor)).padStart(e + 1, "0");
  return ((minor < 0 ? "-" : "") +
    digits.slice(0, -e) +
    "." +
    digits.slice(-e)) as Intl.StringNumericLiteral;
}

/** `minor` units of `currency` in the reader's own number format. Always names the currency. */
export function money(
  minor: number | null,
  currency: string,
  locale: string = currentLocale(),
): string {
  if (minor === null) return "–";
  const e = exponentOf(currency, locale);
  try {
    return new Intl.NumberFormat(locale, {
      style: "currency",
      currency,
      minimumFractionDigits: e,
      maximumFractionDigits: e,
    }).format(majorUnits(minor, e));
  } catch {
    return `${currency} ${minor}`;
  }
}

/** Money with the sign always shown ("+1,200.00", "-5"), for a change. */
export function signedMoney(
  minor: number,
  currency: string,
  locale: string = currentLocale(),
): string {
  const text = money(Math.abs(minor), currency, locale);
  return minor > 0 ? `+${text}` : minor < 0 ? `-${text}` : text;
}

/** Plain amount for a text input ("1234,50" in a decimal-comma locale), no symbol, no grouping. */
export function minorToInput(
  minor: number,
  currency: string,
  locale: string = currentLocale(),
): string {
  const e = exponentOf(currency, locale);
  try {
    return new Intl.NumberFormat(locale, {
      minimumFractionDigits: e,
      maximumFractionDigits: e,
      useGrouping: false,
    }).format(majorUnits(minor, e));
  } catch {
    return String(majorUnits(minor, e));
  }
}

/** Marks that set the direction of text and are not part of a number (a right-to-left locale writes one before "-"). */
const BIDI_MARKS = /[\u200e\u200f\u061c\u202a-\u202e\u2066-\u2069]/g;
/** Every sign read as minus: the hyphen-minus is what is kept. */
const MINUS_SIGNS = ["\u2212", "\u2012", "\u2013", "\ufe63", "\uff0d"];

function symbols(locale: string): {
  decimal: string;
  group: string;
  minus: string;
  digits: string[];
} {
  let decimal = ".";
  let group = ",";
  let minus = "-";
  const digits: string[] = [];
  try {
    const nf = new Intl.NumberFormat(locale);
    // A negative number, so the locale's own minus sign is among the parts (AU-101).
    for (const p of nf.formatToParts(-1234567.5)) {
      if (p.type === "decimal") decimal = p.value;
      if (p.type === "group") group = p.value;
      if (p.type === "minusSign") minus = p.value.replace(BIDI_MARKS, "");
    }
    for (let d = 0; d < 10; d++) digits.push(nf.format(d));
  } catch {
    for (let d = 0; d < 10; d++) digits.push(String(d));
  }
  return { decimal, group, minus, digits };
}

/**
 * A whole number with its digits in groups: threes ("1,234,567"), or twos and a last three ("12,34,567", as in India),
 * with one mark throughout, and no zero first: "0,500" is a decimal typed in another format. `,` stands for the mark.
 */
const GROUPED = /^[1-9]\d{0,2}(,\d{3})+$|^[1-9]\d?(,\d{2})+,\d{3}$/;

/** A whole number without its group marks, or `null` when a mark stands where no group ends. */
function ungrouped(whole: string, group: string): string | null {
  const spaces = /[\s\u00a0\u202f]/g;
  const spaced = whole.replace(spaces, " ");
  const marks = [" ", "'", "\u2019", group.replace(spaces, " ")];
  const mark = marks.find((m) => m !== "" && spaced.includes(m));
  if (mark === undefined) return spaced;
  if (mark !== "," && spaced.includes(",")) return null;
  const plain = spaced.split(mark).join(",");
  return GROUPED.test(plain) ? plain.split(",").join("") : null;
}

/**
 * An amount typed in `locale`'s own format to a number of major units, or `null` when it is not a plain
 * number. The locale's decimal mark is the only decimal mark ("1,5" and "1 234,50" in a decimal-comma
 * locale, "1,234.50" in an English one). Its group mark, a space or an apostrophe may stand between groups of digits, and
 * nowhere else: "12,34" in an English locale is refused, as reading it as 1234 would make 12.34 a hundred times as much
 * (AU-201). A leading minus may be the locale's own sign or a Unicode one, with or without a direction mark, as the
 * locale itself writes a negative number (AU-101).
 */
export function parseAmount(
  text: string,
  locale: string = currentLocale(),
): number | null {
  const amount = decimalDigits(text, locale);
  if (amount === null) return null;
  const n = Number(amount);
  return Number.isFinite(n) ? n : null;
}

/** Retain the typed precision until the currency is known. */
function decimalDigits(text: string, locale: string): string | null {
  const { decimal, group, minus, digits } = symbols(locale);
  let s = text.replace(BIDI_MARKS, "").trim();
  if (s === "") return null;
  for (const sign of [minus, ...MINUS_SIGNS]) {
    if (sign !== "" && sign !== "-" && s.startsWith(sign))
      s = "-" + s.slice(sign.length);
  }
  const negative = s.startsWith("-");
  if (negative) s = s.slice(1).trimStart();
  s = [...s]
    .map((c) => {
      const i = digits.indexOf(c);
      return i >= 0 ? String(i) : c;
    })
    .join("");
  const [typed = "", ...rest] = s.split(decimal);
  const whole = ungrouped(typed, group);
  if (whole === null || !/^\d*$/.test(whole) || rest.length > 1) return null;
  const fraction = rest[0] ?? "";
  if (!/^\d*$/.test(fraction) || (!whole && !fraction)) return null;
  return (
    (negative ? "-" : "") + (whole || "0") + (fraction ? "." + fraction : "")
  );
}

/** How an amount is written in `locale`, for a message about one that cannot be read: "1,234.50", "1.234,50". */
export function amountExample(locale: string = currentLocale()): string {
  return new Intl.NumberFormat(locale, {
    minimumFractionDigits: 2,
    useGrouping: "always",
  }).format(1234.5);
}

/** An amount typed in `locale` to minor units of `currency`, or `null` when it is not a number. */
export function toMinor(
  text: string,
  currency: string,
  locale: string = currentLocale(),
): number | null {
  const amount = decimalDigits(text, locale);
  if (amount === null) return null;
  const [whole, fraction = ""] = amount.split(".");
  const e = exponentOf(currency, locale);
  if (fraction.length > e) return null;
  const minor = Number(whole + fraction.padEnd(e, "0"));
  return Number.isSafeInteger(minor) ? minor : null;
}

/** A currency code as typed: three letters, upper-cased; `null` when it is not three letters. */
export function currencyCode(text: string): string | null {
  const c = text.trim();
  return /^[A-Za-z]{3}$/.test(c) ? c.toUpperCase() : null;
}
