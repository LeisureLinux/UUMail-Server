/*
 * UUMail 悠邮 — Simplified Chinese localization.
 * SPDX-FileCopyrightText: 2026 UUMail contributors
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */

import i18n from 'i18next';
import { initReactI18next } from 'react-i18next';
import en from './en.json';
import zhCN from './zh-CN.json';

const RTL_LANGUAGES = ['ar', 'he', 'fa', 'ur'];

export const UI_LANGUAGES = [
  { code: 'en', name: 'English' },
  { code: 'zh-CN', name: '简体中文' },
] as const;

export type UiLanguage = (typeof UI_LANGUAGES)[number]['code'];

const STORAGE_KEY = 'uumail-ui-language';

export function normalizeUiLanguage(locale: string): UiLanguage {
  const tag = locale.toLowerCase().replace('_', '-');
  if (tag === 'zh-cn' || tag === 'zh-hans' || tag === 'zh-sg' || tag === 'zh' || tag.startsWith('zh-')) {
    return 'zh-CN';
  }
  return 'en';
}

function initialLanguage(): UiLanguage {
  try {
    const stored = localStorage.getItem(STORAGE_KEY);
    if (stored) return normalizeUiLanguage(stored);
  } catch {
    // localStorage may be blocked.
  }
  // UUMail 悠邮默认使用简体中文；用户可在菜单中切换为 English。
  return 'zh-CN';
}

function applyDirection(lang: string) {
  const isRtl = RTL_LANGUAGES.includes(lang.split('-')[0]);
  document.documentElement.dir = isRtl ? 'rtl' : 'ltr';
  document.documentElement.lang = lang;
}

i18n.use(initReactI18next).init({
  resources: {
    en: { translation: en },
    'zh-CN': { translation: zhCN },
  },
  lng: initialLanguage(),
  fallbackLng: 'en',
  interpolation: { escapeValue: false },
});

// i18next 在 supportedLngs + fallbackLng 组合下可能把 resolvedLanguage 解析为
// fallback（en），显式 changeLanguage 确保真正使用简体中文资源。
i18n.changeLanguage(initialLanguage());
applyDirection(i18n.language);

/** Apply a language chosen by the user. */
export function setLocale(locale: string) {
  // 服务器账户 locale 默认 en-US；若用户未显式选择语言则保留简体中文。
  if (locale && normalizeUiLanguage(locale) === 'en') {
    try {
      if (!localStorage.getItem(STORAGE_KEY)) {
        const lang0: UiLanguage = 'zh-CN';
        i18n.changeLanguage(lang0);
        applyDirection(lang0);
        return;
      }
    } catch {}
  }
  const lang = normalizeUiLanguage(locale);
  i18n.changeLanguage(lang);
  applyDirection(lang);
  try {
    localStorage.setItem(STORAGE_KEY, lang);
  } catch {
    // Ignore storage failures.
  }
}

export default i18n;
