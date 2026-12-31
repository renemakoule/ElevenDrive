import { type SupportedLanguage } from "../services/deepLDictionary";
import { frLocale } from "./locales/fr";
import { enLocale } from "./locales/en";
import { esLocale } from "./locales/es";
import { arLocale } from "./locales/ar";
import { authPwaTranslations } from "./modules/authPwa";
import { candidatMoniteurTranslations } from "./modules/candidatMoniteur";
import { guichetManagerTranslations } from "./modules/guichetManager";
import { pedagogieArchivageTranslations } from "./modules/pedagogieArchivage";
import { superadminTranslations } from "./modules/superadmin";
import { landingTranslations } from "./modules/landing";

export const UI_LOCALES: Record<SupportedLanguage, Record<string, string>> = {
  fr: frLocale,
  en: {
    ...enLocale,
    ...authPwaTranslations.en,
    ...candidatMoniteurTranslations.en,
    ...guichetManagerTranslations.en,
    ...pedagogieArchivageTranslations.en,
    ...superadminTranslations.en,
    ...landingTranslations.en,
  },
  es: {
    ...esLocale,
    ...authPwaTranslations.es,
    ...candidatMoniteurTranslations.es,
    ...guichetManagerTranslations.es,
    ...pedagogieArchivageTranslations.es,
    ...superadminTranslations.es,
    ...landingTranslations.es,
  },
  ar: {
    ...arLocale,
    ...authPwaTranslations.ar,
    ...candidatMoniteurTranslations.ar,
    ...guichetManagerTranslations.ar,
    ...pedagogieArchivageTranslations.ar,
    ...superadminTranslations.ar,
    ...landingTranslations.ar,
  },
};

/**
 * Traduit un libellé d'interface de façon 100 % locale (0 ms, hors-ligne, zéro appel API).
 */
export function translateUi(textOrKey: string, lang: SupportedLanguage): string {
  if (!textOrKey || typeof textOrKey !== "string") return "";
  if (lang === "fr") return textOrKey;

  const trimmed = textOrKey.trim();
  if (!trimmed) return textOrKey;

  const dict = UI_LOCALES[lang];
  if (dict && dict[trimmed]) {
    return dict[trimmed];
  }

  return textOrKey;
}
