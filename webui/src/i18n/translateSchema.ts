/*
 * UUMail 悠邮 — 服务端 schema 字段中文翻译。
 * SPDX-FileCopyrightText: 2026 UUMail contributors
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */

import i18n from '@/i18n';
import { SCHEMA_ZH } from '@/i18n/schema-zh';
import type { Schema } from '@/types/schema';

// 只翻译这些 key 的字符串值，避免误改 ID / 协议名 / 路径等。
const TRANSLATABLE_KEYS = new Set([
  'name',
  'label',
  'keyLabel',
  'title',
  'subtitle',
  'description',
  'singularName',
  'pluralName',
]);

// 这些路径下的数据不应被翻译（枚举值、技术标识等由其它机制处理）。
const SKIP_CONTAINERS = new Set(['enums', 'permissions', 'capabilities']);

function translateValue(value: unknown, containerKey?: string): unknown {
  if (typeof value === 'string') {
    if (containerKey && SKIP_CONTAINERS.has(containerKey)) return value;
    return SCHEMA_ZH[value] ?? value;
  }
  if (Array.isArray(value)) {
    return value.map((item) => translateValue(item, containerKey));
  }
  if (value && typeof value === 'object') {
    const result: Record<string, unknown> = {};
    for (const [key, val] of Object.entries(value)) {
      result[key] = TRANSLATABLE_KEYS.has(key) ? translateValue(val, key) : translateValue(val, containerKey);
    }
    return result;
  }
  return value;
}

/**
 * 服务端 schema 的 label/description 是英文硬编码，这里按映射表翻译成中文。
 * 未命中的字符串保持原样（英文），方便增量补充。
 */
export function translateSchema(schema: Schema): Schema {
  if (i18n.resolvedLanguage !== 'zh-CN') return schema;
  return translateValue(schema) as Schema;
}
