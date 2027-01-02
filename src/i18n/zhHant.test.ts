import { describe, expect, it } from "vitest";
import {
  LANGUAGE_OPTIONS,
  createI18n,
  isSimplifiedChineseLocale,
  isTraditionalChineseLocale,
  normalizeLanguage,
  resolveActiveLocale,
} from "./index";

describe("zh-Hant locale integration", () => {
  it("resolves Traditional region/script locales without stealing Simplified", () => {
    for (const locale of ["zh-TW", "zh-HK", "zh-MO", "zh-Hant", "zh-Hant-HK", "zh_TW.UTF-8"]) {
      expect(resolveActiveLocale("system", locale), locale).toBe("zh-Hant");
      expect(isTraditionalChineseLocale(locale), locale).toBe(true);
      expect(isSimplifiedChineseLocale(locale), locale).toBe(false);
    }
    for (const locale of ["zh-CN", "zh-SG", "zh-Hans", "zh-Hans-TW"]) {
      expect(resolveActiveLocale("system", locale), locale).toBe("zh-Hans");
      expect(isSimplifiedChineseLocale(locale), locale).toBe(true);
      expect(isTraditionalChineseLocale(locale), locale).toBe(false);
    }
    expect(resolveActiveLocale("system", "en-US")).toBe("en");
  });

  it("persists/normalizes zh-Hant and exposes it as a language option", () => {
    expect(normalizeLanguage("zh-Hant")).toBe("zh-Hant");
    expect(normalizeLanguage("unknown")).toBe("system");
    expect(LANGUAGE_OPTIONS).toEqual(["system", "en", "zh-Hans", "zh-Hant"]);
    expect(resolveActiveLocale("zh-Hant", "en-US")).toBe("zh-Hant");
    expect(resolveActiveLocale("zh-Hans", "zh-Hant-HK")).toBe("zh-Hans");
    expect(resolveActiveLocale("en", "zh-Hant-HK")).toBe("en");
  });

  it("renders Traditional catalog values and preserves explicit English", () => {
    const i18n = createI18n("zh-Hant", "zh-TW");
    expect(i18n.locale.value).toBe("zh-Hant");
    expect(i18n.t("settings.language.label")).toBe("語言");
    expect(i18n.t("settings.language.effective", { language: "繁體中文" })).toBe(
      "目前使用 繁體中文",
    );
    expect(i18n.t("github.followers")).toBe("追蹤者");
    expect(i18n.t("menu.settings")).toBe("設定");
    const english = createI18n("en", "zh-TW");
    expect(english.locale.value).toBe("en");
    expect(english.t("settings.language.label")).toBe("Language");
  });
});
