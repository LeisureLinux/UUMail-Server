/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <contact@freelamp.com>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */

import { useEffect, useSyncExternalStore } from 'react';
import { useTranslation } from 'react-i18next';
import { getLogoState, loadLogoOnce, subscribeToLogo } from '@/lib/logoCache';

export function DefaultLogo() {
  const { t } = useTranslation();
  return (
    <svg
      xmlns="http://www.w3.org/2000/svg"
      viewBox="0 0 360 96"
      aria-label={t('logo.stalwartAlt', 'UUMail 悠邮 Logo')}
      className="h-7 w-auto max-w-[320px]"
      role="img"
    >
      <g transform="translate(0, 8) scale(0.16)" stroke-linecap="round" stroke-linejoin="round">
        <path d="M104 206 L104 354 Q104 378 128 378 H384 Q408 378 408 354 V206 L278 300 Q256 315 234 300 Z"
              fill="#D7F0E6" stroke="#0E6B54" stroke-width="15"/>
        <path d="M142 168 H370 Q382 168 382 180 V282 Q382 294 370 294 H142 Q130 294 130 282 V180 Q130 168 142 168 Z"
              fill="#FFFFFF" stroke="#0E6B54" stroke-width="15"/>
        <path d="M150 234 H250 M274 234 H362" stroke="#F2A93B" stroke-width="13"/>
        <path d="M150 264 H330" stroke="#1E9B75" stroke-width="13"/>
        <path d="M104 206 L234 300 Q256 315 278 300 L408 206" fill="none" stroke="#0E6B54" stroke-width="15"/>
      </g>
      <text x="86" y="52" font-family="Inter, system-ui, sans-serif" font-size="34" font-weight="700" fill="#0E6B54">
        UUMail
      </text>
      <text x="86" y="78" font-family="system-ui, sans-serif" font-size="18" fill="#1E9B75">
        悠邮
      </text>
    </svg>
  );
}

export default function Logo() {
  const { t } = useTranslation();
  const logo = useSyncExternalStore(subscribeToLogo, getLogoState, getLogoState);

  useEffect(() => {
    loadLogoOnce();
  }, []);

  if (logo.status === 'custom') {
    return <img src={logo.url} alt={t('logo.alt', 'Logo')} className="h-7 w-auto max-w-[220px] object-contain" />;
  }

  if (logo.status === 'loading') {
    return <span className="block h-7 w-[140px]" aria-hidden="true" />;
  }

  return <DefaultLogo />;
}
