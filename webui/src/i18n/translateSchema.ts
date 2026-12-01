/*
 * UUMail 悠邮 — 服务端 schema 字段中文翻译。
 * SPDX-FileCopyrightText: 2026 UUMail contributors
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */

import i18n from '@/i18n';
import { SCHEMA_ZH } from '@/i18n/schema-zh';
import type { Schema } from '@/types/schema';

/**
 * 只翻译“显示文本”字段的值。
 *
 * 关键：绝不能翻译标识符，否则会破坏协议往返：
 *  - `name`（variant 名，如 Password/AppPassword，会被当成 `@type` 提交）
 *  - `viewName` / `objectName` / `schemaName` / 属性键
 *  - enum 值、filtersStatic、表达式（if/then/else）
 */
const TEXT_KEYS = new Set([
  'label',
  'keyLabel',
  'title',
  'subtitle',
  'description',
  'explanation',
  'placeholder',
  'singularName',
  'pluralName',
  'defaultDisplayName',
  'fromName',
  'defaultSubject',
]);

/**
 * 导航（layouts）里的 `name` 是显示文本，可以翻译；
 * 其它位置的 `name` 多为标识符，保持原样。
 */
const LAYOUT_TEXT_KEYS = new Set([...TEXT_KEYS, 'name']);

// 这些容器里全是不可翻译的数据（枚举值、过滤器值、表达式等）。
const DATA_CONTAINERS = new Set([
  'enums',
  'filtersStatic',
  'filter',
  'sort',
  'if',
  'then',
  'else',
]);

type KeySet = ReadonlySet<string>;

function translateNode(value: unknown, key: string | null, keys: KeySet): unknown {
  if (typeof value === 'string') {
    return key && keys.has(key) ? (SCHEMA_ZH[value] ?? value) : value;
  }
  if (Array.isArray(value)) {
    return value.map((item) => translateNode(item, null, keys));
  }
  if (value && typeof value === 'object') {
    const out: Record<string, unknown> = {};
    for (const [k, v] of Object.entries(value)) {
      out[k] = DATA_CONTAINERS.has(k) ? v : translateNode(v, k, keys);
    }
    return out;
  }
  return value;
}

/**
 * 服务端 schema 的 label/description 等是英文硬编码，这里按映射表翻译成中文。
 * 未命中的字符串保持原样（英文）。标识符与数据值一律不翻译。
 */
export function translateSchema(schema: Schema): Schema {
  if (i18n.resolvedLanguage !== 'zh-CN') return schema;
  const out: Record<string, unknown> = {};
  for (const [k, v] of Object.entries(schema)) {
    out[k] = translateNode(v, null, k === 'layouts' ? LAYOUT_TEXT_KEYS : TEXT_KEYS);
  }
  return out as unknown as Schema;
}
