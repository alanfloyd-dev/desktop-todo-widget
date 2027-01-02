import { describe, expect, it } from "vitest";
import { en, zhHans, zhHant } from "./catalog";

/**
 * The catalogs' structural contract: all locales carry exactly the same key
 * set, so a localized surface can never render an untranslated raw key in
 * one language while working in the other. The G2 GitHub keys ride the same
 * invariant as every other module's copy.
 */
describe("i18n catalog parity", () => {
  it("all locales carry exactly the same key set", () => {
    const enKeys = Object.keys(en).sort();
    expect(Object.keys(zhHans).sort()).toEqual(enKeys);
    expect(Object.keys(zhHant).sort()).toEqual(enKeys);
  });

  it("carries the GitHub search plane's copy in all locales (G2)", () => {
    for (const key of [
      "github.openIssues",
      "github.pullRequests",
      "github.searchLoading",
      "github.searchUnavailable",
      "github.error.searchIncomplete",
    ]) {
      expect(en[key], `en missing ${key}`).toBeTruthy();
      expect(zhHans[key], `zh-Hans missing ${key}`).toBeTruthy();
      expect(zhHant[key], `zh-Hant missing ${key}`).toBeTruthy();
    }
  });

  it("does not leak interpolation placeholders between locales", () => {
    const placeholder = /\{(\w+)\}/g;
    for (const key of Object.keys(en)) {
      const enParams = [...en[key].matchAll(placeholder)].map((m) => m[1]).sort();
      const zhParams = [...(zhHans[key] ?? "").matchAll(placeholder)].map((m) => m[1]).sort();
      expect(zhParams, `zh-Hans placeholder mismatch on ${key}`).toEqual(enParams);
      const zhHantParams = [...(zhHant[key] ?? "").matchAll(placeholder)]
        .map((m) => m[1])
        .sort();
      expect(zhHantParams, `zh-Hant placeholder mismatch on ${key}`).toEqual(enParams);
    }
  });
});
