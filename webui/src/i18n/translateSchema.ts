/*
 * UUMail 悠邮 — 服务端 schema 字段中文翻译。
 * SPDX-FileCopyrightText: 2026 UUMail contributors
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */

import i18n from '@/i18n';
import { SCHEMA_ZH } from '@/i18n/schema-zh';
import type { Schema } from '@/types/schema';

// 只翻译这些字段的“显示文本”值：label/title/description 等。
// 注意：绝不能翻译 enum 值、filter 值（如 filtersStatic.@type = "User"）、
// ID、字段名、表达式等——那些是数据，翻译后会破坏查询和表单逻辑。
const TEXT_KEYS = new Set([
  'label',
  'keyLabel',
  'title',
  'subtitle',
  'description',
  'explanation',
  'placeholder',
  'name',
  'singularName',
  'pluralName',
  'defaultDisplayName',
  'fromName',
  'defaultSubject',
]);

// 这些容器里全是不可翻译的数据（枚举值、过滤器值、表达式等）。
const DATA_CONTAINERS = new Set([
  'enums',
  'filtersStatic',
  'enum',
  'value',
  'values',
  'default',
  'if',
  'then',
  'else',
  'filter',
  'sort',
  'queryEmailAliases',
  'queryLogin',
  'queryMemberOf',
  'queryRecipient',
]);

function translateNode(value: unknown, key: string | null): unknown {
  // 只对“显示文本字段”的字符串值做翻译；其余字符串原样保留。
  if (typeof value === 'string') {
    if (key && TEXT_KEYS.has(key)) return SCHEMA_ZH[value] ?? value;
    return value;
  }
  if (Array.isArray(value)) {
    // 数组元素继承父 key（如 columns[].label 的父是 columns，但元素内部会按自己的 key 处理）
    return value.map((item) => translateNode(item, null));
  }
  if (value && typeof value === 'object') {
    const out: Record<string, unknown> = {};
    for (const [k, v] of Object.entries(value)) {
      out[k] = DATA_CONTAINERS.has(k) ? v : translateNode(v, k);
    }
    return out;
  }
  return value;
}

/**
 * 服务端 schema 的 label/description 等是英文硬编码，这里按映射表翻译成中文。
 * 未命中的字符串保持原样（英文）。enum/filter 值等数据不会被翻译。
 */
export function translateSchema(schema: Schema): Schema {
  if (i18n.resolvedLanguage !== 'zh-CN') return schema;
  return translateNode(schema, null) as Schema;
}
