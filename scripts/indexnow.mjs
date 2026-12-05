// 把 sitemap 中的 URL 主动推送给 IndexNow（Bing / Yandex 共享接口）
// 用法：
//   npm run seo:indexnow                手动提交，失败返回非 0
//   npm run seo:indexnow -- --dry-run   只打印，不发请求
//   npm run seo:indexnow -- --ci        由 Cloudflare Pages 构建调用：预览分支跳过，失败不阻断部署
import fs from 'node:fs'
import path from 'node:path'

const host = 'netassistant.trydo.top'
const key = '60d833f059a29686ddd9bdc4d969da27'
const keyLocation = `https://${host}/${key}.txt`
const sitemapPath = path.resolve('docs/.vitepress/dist/sitemap.xml')
const dryRun = process.argv.includes('--dry-run')
const ci = process.argv.includes('--ci')
const productionBranch = process.env.INDEXNOW_PRODUCTION_BRANCH || 'main'
const cfBranch = process.env.CF_PAGES_BRANCH

// CI 模式下不阻断部署：只告警并返回 0
const fail = async (message) => {
  if (ci) {
    console.warn(`[indexnow] ${message}（CI 模式，已跳过）`)
    process.exit(0)
  }
  console.error(message)
  process.exit(1)
}

if (ci && cfBranch && cfBranch !== productionBranch) {
  console.log(`[indexnow] 当前为预览分支 ${cfBranch}，跳过提交`)
  process.exit(0)
}

if (!fs.existsSync(sitemapPath)) {
  await fail(`找不到 sitemap：${sitemapPath}，请先执行 npm run docs:build`)
}

const keyFile = path.resolve(`docs/public/${key}.txt`)
if (!fs.existsSync(keyFile) || fs.readFileSync(keyFile, 'utf8').trim() !== key) {
  await fail(`IndexNow 密钥文件缺失或不匹配：${keyFile}`)
}

const urls = [...fs.readFileSync(sitemapPath, 'utf8').matchAll(/<loc>([^<]+)<\/loc>/g)].map(
  (m) => m[1]
)

if (urls.length === 0) {
  await fail('sitemap 中没有可提交的 URL')
}

console.log(`待提交 ${urls.length} 个 URL，host=${host}`)
if (dryRun) {
  console.log(urls.join('\n'))
  process.exit(0)
}

let res
try {
  res = await fetch('https://api.indexnow.org/indexnow', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json; charset=utf-8' },
    body: JSON.stringify({ host, key, keyLocation, urlList: urls })
  })
} catch (error) {
  await fail(`请求 IndexNow 失败：${error instanceof Error ? error.message : String(error)}`)
  process.exit(0)
}

console.log(`IndexNow 响应：${res.status} ${res.statusText}`)
if (!res.ok) {
  const body = await res.text()
  // 403 通常是密钥文件还没部署上线，首次部署后手动再跑一次即可
  await fail(`IndexNow 拒绝请求（${res.status}）：${body}\n请确认 ${keyLocation} 已可访问`)
}
