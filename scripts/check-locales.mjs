// 校验 locales/*.yml 的七语种词条完整性（按缩进解析，无第三方依赖）
// 用法：
//   node scripts/check-locales.mjs                输出缺失统计，有缺失时返回非 0
//   node scripts/check-locales.mjs --quiet        仅错误/结果行
//   node scripts/check-locales.mjs --list         额外列出缺失 key
import fs from 'node:fs'
import path from 'node:path'

const LOCALES = ['zh-CN', 'en', 'ja', 'de', 'ru', 'pt-BR', 'es']
const localeDir = path.resolve('locales')
const args = new Set(process.argv.slice(2))
const quiet = args.has('--quiet')
const list = args.has('--list')

// 解析为 [{ file, section, key }]，每个 key 对应记录出现过的语种
// 结构固定：顶层 section（缩进 0）→ key（缩进 2）→ 语种（缩进 4）
const entries = []

for (const file of fs.readdirSync(localeDir).filter((f) => f.endsWith('.yml')).sort()) {
  const lines = fs.readFileSync(path.join(localeDir, file), 'utf8').split(/\r?\n/)
  let section = null
  let key = null
  for (let i = 0; i < lines.length; i++) {
    const line = lines[i]
    if (!line.trim() || line.trim().startsWith('#')) continue
    const indent = line.match(/^ */)[0].length
    const body = line.slice(indent)
    if (indent === 0) {
      const m = body.match(/^([^:]+):\s*$/)
      section = m ? m[1] : null
      key = null
    } else if (indent === 2) {
      const m = body.match(/^([^:]+):\s*$/)
      if (!m || !section) {
        key = null
        continue
      }
      key = { file, section, key: m[1], line: i + 1, locales: new Set() }
      entries.push(key)
    } else if (indent === 4 && key) {
      const m = body.match(/^([^:]+):/)
      if (m) key.locales.add(m[1].trim())
    }
  }
}

const bySection = new Map()
const missingByLocale = Object.fromEntries(LOCALES.map((l) => [l, 0]))
const unknown = []

for (const entry of entries) {
  for (const locale of entry.locales) {
    if (!LOCALES.includes(locale)) unknown.push(`${entry.file}:${entry.section}.${entry.key} 未知语种 ${locale}`)
  }
  if (!bySection.has(entry.section)) bySection.set(entry.section, { total: 0, missing: Object.fromEntries(LOCALES.map((l) => [l, 0])) })
  const bucket = bySection.get(entry.section)
  bucket.total++
  for (const locale of LOCALES) {
    if (!entry.locales.has(locale)) {
      bucket.missing[locale]++
      missingByLocale[locale]++
      if (list) console.log(`缺失 ${locale.padEnd(5)} ${entry.file}:${entry.section}.${entry.key} (L${entry.line})`)
    }
  }
}

for (const u of unknown) console.error(`[warn] ${u}`)

const total = entries.length
if (!quiet) {
  console.log(`词条总数：${total}（来自 locales/*.yml）`)
}
let hasMissing = false
for (const locale of LOCALES) {
  const n = missingByLocale[locale]
  if (n > 0) hasMissing = true
  console.log(`${locale.padEnd(5)} 缺失 ${n}`)
}

if (hasMissing && !list) {
  console.log('\n按段统计（仅列出有缺失的段）：')
  for (const [section, bucket] of bySection) {
    const parts = LOCALES.filter((l) => bucket.missing[l] > 0).map((l) => `${l}=${bucket.missing[l]}`)
    if (parts.length) console.log(`  ${section.padEnd(24)} 共 ${bucket.total} 条  缺失：${parts.join(', ')}`)
  }
}

process.exit(hasMissing ? 1 : 0)
