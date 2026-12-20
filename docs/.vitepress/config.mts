import fs from 'node:fs'
import path from 'node:path'
import { defineConfig } from 'vitepress'

// 默认走 GitHub Pages 子路径；Cloudflare Pages 构建时设置 VITEPRESS_BASE=/ 覆盖
const base = process.env.VITEPRESS_BASE || '/NetAssistant/'

const siteUrl = 'https://netassistant.trydo.top'
const ogImage = `${siteUrl}/og-cover.png`

type LocaleCode = 'zh' | 'en' | 'ja' | 'de' | 'ru' | 'pt-BR' | 'es'

// 语言清单：dir 为内容目录（英文为根目录），hreflang 用于 alternates，ogLocale 用于 Open Graph
const localeList: {
  code: LocaleCode
  dir: string
  hreflang: string
  ogLocale: string
  home: string
}[] = [
  { code: 'en', dir: '', hreflang: 'en-US', ogLocale: 'en_US', home: 'Home' },
  { code: 'zh', dir: 'zh', hreflang: 'zh-CN', ogLocale: 'zh_CN', home: '首页' },
  { code: 'ja', dir: 'ja', hreflang: 'ja-JP', ogLocale: 'ja_JP', home: 'ホーム' },
  { code: 'de', dir: 'de', hreflang: 'de-DE', ogLocale: 'de_DE', home: 'Startseite' },
  { code: 'ru', dir: 'ru', hreflang: 'ru-RU', ogLocale: 'ru_RU', home: 'Главная' },
  { code: 'pt-BR', dir: 'pt-BR', hreflang: 'pt-BR', ogLocale: 'pt_BR', home: 'Início' },
  { code: 'es', dir: 'es', hreflang: 'es-ES', ogLocale: 'es_ES', home: 'Inicio' }
]

const defaultDescription: Record<LocaleCode, string> = {
  zh: 'NetAssistant 是基于 Rust 的开源跨平台网络调试工具：TCP/UDP 客户端与服务端、MQTT 3.1.1 / 5.0、内置工具箱、四种解码器与 TCP/UDP 高并发压测，支持 Windows、Linux、macOS。',
  en: 'NetAssistant is an open-source Rust network debugging tool: TCP/UDP client & server, MQTT 3.1.1 / 5.0, built-in toolbox, four decoders and TCP/UDP stress testing for Windows, Linux and macOS.',
  ja: 'Rust 製の高性能クロスプラットフォーム・ネットワーク診断ツール。Windows・Linux・macOS（x64 / ARM64）対応で、TCP/UDP クライアント＆サーバー、複数のデコーダー、メッセージ管理、高負荷テストを搭載。',
  de: 'Ein hochperformantes, plattformübergreifendes Netzwerk-Debugging-Tool auf Rust-Basis für Windows, Linux und macOS (x64 / ARM64) mit TCP/UDP-Client und -Server, mehreren Decodern, Nachrichtenverwaltung und Lasttests.',
  ru: 'Высокопроизводительный кроссплатформенный инструмент отладки сети на Rust для Windows, Linux и macOS (x64 / ARM64): TCP/UDP-клиент и сервер, декодеры, управление сообщениями и нагрузочное тестирование.',
  'pt-BR':
    'Ferramenta de depuração de rede multiplataforma de alta performance escrita em Rust, para Windows, Linux e macOS (x64 / ARM64), com cliente e servidor TCP/UDP, decodificadores, gerenciamento de mensagens e testes de carga.',
  es: 'Herramienta de depuración de red multiplataforma de alto rendimiento escrita en Rust para Windows, Linux y macOS (x64 / ARM64), con cliente y servidor TCP/UDP, decodificadores, gestión de mensajes y pruebas de carga.'
}

// 面包屑与结构化数据所需的页面名称；key 为去掉 .md 与语言目录前缀后的路径
const pageNames: Record<string, Partial<Record<LocaleCode, string>>> = {
  features: { zh: '功能特性', en: 'Features' },
  download: {
    zh: '下载',
    en: 'Download',
    ja: 'ダウンロード',
    de: 'Download',
    ru: 'Скачать',
    'pt-BR': 'Download',
    es: 'Descargar'
  },
  faq: {
    zh: '常见问题',
    en: 'FAQ',
    ja: 'よくある質問',
    de: 'FAQ',
    ru: 'FAQ',
    'pt-BR': 'Perguntas frequentes',
    es: 'Preguntas frecuentes'
  },
  comparison: { zh: '网络调试工具对比', en: 'Network Debugging Tool Comparison' },
  'comparison-mqttx': { zh: 'vs MQTTX', en: 'vs MQTTX', de: 'vs. MQTTX', es: 'vs. MQTTX', 'pt-BR': 'vs. MQTTX', ru: 'vs. MQTTX' },
  changelog: { zh: '更新日志', en: 'Changelog' },
  'guide/index': { zh: '使用指南', en: 'Guide' },
  'guide/tcp-udp': { zh: 'TCP/UDP 调试', en: 'TCP/UDP Debugging' },
  'guide/pipeline': { zh: '管道编辑指南', en: 'Pipeline Editor' },
  'guide/mqtt': {
    zh: 'MQTT 调试',
    en: 'MQTT Debugging',
    de: 'MQTT-Anleitung',
    es: 'Tutorial de MQTT',
    'pt-BR': 'Tutorial de MQTT',
    ru: 'Руководство по MQTT'
  },
  'mqtt-client': {
    zh: 'MQTT 客户端',
    en: 'MQTT Client',
    ja: 'MQTT クライアント',
    de: 'MQTT-Client',
    es: 'Cliente MQTT',
    'pt-BR': 'Cliente MQTT',
    ru: 'MQTT-клиент'
  },
  'mqtt-troubleshooting': {
    zh: 'MQTT 排错',
    en: 'MQTT Troubleshooting',
    de: 'MQTT-Fehlerbehebung',
    es: 'Solución de problemas de MQTT',
    'pt-BR': 'Solução de problemas de MQTT',
    ru: 'Устранение неполадок MQTT'
  },
  'mqtt-tls': { zh: 'MQTT TLS', en: 'MQTT TLS', de: 'MQTT TLS', es: 'MQTT TLS', 'pt-BR': 'MQTT TLS', ru: 'MQTT TLS' },
  'mqtt-5': { zh: 'MQTT 5.0', en: 'MQTT 5.0', de: 'MQTT 5.0', es: 'MQTT 5.0', 'pt-BR': 'MQTT 5.0', ru: 'MQTT 5.0' },
  'mqtt-testing': {
    zh: 'MQTT 测试场景',
    en: 'MQTT Testing',
    de: 'MQTT-Testszenarien',
    es: 'Pruebas de MQTT',
    'pt-BR': 'Testes de MQTT',
    ru: 'Тестирование MQTT'
  },
  'compare/mqtt-explorer': {
    zh: 'MQTT Explorer 对比',
    en: 'MQTT Explorer Comparison',
    de: 'Vergleich mit MQTT Explorer',
    es: 'Comparativa con MQTT Explorer',
    'pt-BR': 'Comparativo com o MQTT Explorer',
    ru: 'Сравнение с MQTT Explorer'
  },
  'mqtt-client-windows': { zh: 'Windows MQTT 客户端', en: 'MQTT Client for Windows' },
  'mqtt-client-mac': { zh: 'macOS MQTT 客户端', en: 'MQTT Client for macOS' },
  'mqtt-client-linux': { zh: 'Linux MQTT 客户端', en: 'MQTT Client for Linux' },
  'compare/mqtt-fx': {
    zh: 'MQTT.fx 对比',
    en: 'MQTT.fx Comparison',
    de: 'Vergleich mit MQTT.fx',
    es: 'Comparativa con MQTT.fx',
    'pt-BR': 'Comparativo com o MQTT.fx',
    ru: 'Сравнение с MQTT.fx'
  },
  'mqtt-faq': {
    zh: 'MQTT 常见问题',
    en: 'MQTT FAQ',
    de: 'MQTT-FAQ',
    es: 'Preguntas frecuentes sobre MQTT',
    'pt-BR': 'Perguntas frequentes sobre MQTT',
    ru: 'FAQ по MQTT'
  },
  'mqtt': {
    zh: 'MQTT 调试指南',
    en: 'MQTT Debugging Guide',
    de: 'MQTT-Debugging-Anleitung',
    es: 'Guía de depuración MQTT',
    'pt-BR': 'Guia de depuração MQTT',
    ru: 'Руководство по отладке MQTT'
  },
  'compare/index': {
    zh: 'MQTT 客户端对比',
    en: 'MQTT Client Comparison',
    de: 'MQTT-Client-Vergleich',
    es: 'Comparativa de clientes MQTT',
    'pt-BR': 'Comparativo de clientes MQTT',
    ru: 'Сравнение MQTT-клиентов'
  },
  'compare/netassist': { zh: 'NetAssist 对比', en: 'NetAssist Comparison' },
  'guide/stress': { zh: '压力测试', en: 'Stress Testing' },
  'tcp-debug-tool': { zh: 'TCP 调试工具', en: 'TCP Debug Tool', ja: 'TCP デバッグツール' },
  'udp-debug-tool': { zh: 'UDP 调试工具', en: 'UDP Debug Tool', ja: 'UDP デバッグツール' },
  'socket-debug-tool': { zh: 'Socket 调试工具', en: 'Socket Debug Tool' },
  'tcp-sticky-packet': { zh: 'TCP 粘包处理', en: 'TCP Sticky Packets' },
  'tcp-stress-test': { zh: 'TCP/UDP 压力测试', en: 'TCP/UDP Stress Testing' },
  'modbus-tcp': { zh: 'Modbus TCP 调试', en: 'Modbus TCP Debugging' },
  'hex-send': { zh: '十六进制发送', en: 'Hex Send' },
  'udp-broadcast-device-discovery': { zh: 'UDP 广播设备发现', en: 'UDP Broadcast Discovery' },
  'windows-network-debug-tool': { zh: 'Windows 网络调试助手', en: 'Windows Network Debugging Tool' },
  'mac-network-debug-tool': { zh: 'macOS 网络调试助手', en: 'macOS Network Debugging Tool' },
  'linux-network-debug-tool': { zh: 'Linux 网络调试助手', en: 'Linux Network Debugging Tool' },
  'pipeline-language': { zh: '消息展示管线语言参考', en: 'Pipeline Language Reference' },
  'pipeline-cookbook': { zh: '管道上手与配方', en: 'Pipeline Cookbook' }
}

// 面包屑父级：值为父页面的 pathKey（去掉 .md），未列出的页面直接挂在首页下
const breadcrumbParents: Record<string, string> = {
  // TCP/UDP 工具页统一挂到调试教程
  'tcp-debug-tool': 'guide/tcp-udp',
  'udp-debug-tool': 'guide/tcp-udp',
  'socket-debug-tool': 'guide/tcp-udp',
  'hex-send': 'guide/tcp-udp',
  'modbus-tcp': 'guide/tcp-udp',
  'tcp-sticky-packet': 'guide/tcp-udp',
  'tcp-stress-test': 'guide/tcp-udp',
  'udp-broadcast-device-discovery': 'guide/tcp-udp',
  // MQTT 内容页统一挂到 MQTT 枢纽页
  'mqtt-client': 'mqtt',
  'mqtt-5': 'mqtt',
  'mqtt-tls': 'mqtt',
  'mqtt-testing': 'mqtt',
  'mqtt-faq': 'mqtt',
  'mqtt-troubleshooting': 'mqtt',
  'mqtt-client-windows': 'mqtt',
  'mqtt-client-mac': 'mqtt',
  'mqtt-client-linux': 'mqtt',
  // 平台页挂到下载页
  'windows-network-debug-tool': 'download',
  'mac-network-debug-tool': 'download',
  'linux-network-debug-tool': 'download',
  // 对比页各归其类
  'compare/mqtt-explorer': 'compare/index',
  'compare/mqtt-fx': 'compare/index',
  'comparison-mqttx': 'compare/index',
  'compare/netassist': 'comparison'
}

// MQTT 侧栏标签；各语种复用同一套结构，只替换文案与链接前缀
type MqttSidebarLabels = {
  group: string
  overview: string
  client: string
  tutorial: string
  troubleshooting: string
  tls: string
  mqtt5: string
  testing: string
  compareGroup: string
  vsMqttx: string
  vsExplorer: string
  vsMqttFx: string
  // 有平台落地页的语种传入平台分组，否则 FAQ 并入第一组
  extraGroup?: string
  windows?: string
  mac?: string
  linux?: string
  faq: string
}

const buildMqttSidebar = (prefix: string, l: MqttSidebarLabels) => {
  const p = (key: string) => `${prefix}/${key}`
  const sidebar = [
    {
      text: l.group,
      items: [
        { text: l.overview, link: p('mqtt') },
        { text: l.client, link: p('mqtt-client') },
        { text: l.tutorial, link: p('guide/mqtt') },
        { text: l.troubleshooting, link: p('mqtt-troubleshooting') },
        { text: l.tls, link: p('mqtt-tls') },
        { text: l.mqtt5, link: p('mqtt-5') },
        { text: l.testing, link: p('mqtt-testing') }
      ]
    },
    {
      text: l.compareGroup,
      items: [
        { text: l.vsMqttx, link: p('comparison-mqttx') },
        { text: l.vsExplorer, link: p('compare/mqtt-explorer') },
        { text: l.vsMqttFx, link: p('compare/mqtt-fx') }
      ]
    }
  ] as { text: string; items: { text: string; link: string }[] }[]

  if (l.extraGroup) {
    const items: { text: string; link: string }[] = []
    if (l.windows) items.push({ text: l.windows, link: p('mqtt-client-windows') })
    if (l.mac) items.push({ text: l.mac, link: p('mqtt-client-mac') })
    if (l.linux) items.push({ text: l.linux, link: p('mqtt-client-linux') })
    items.push({ text: l.faq, link: p('mqtt-faq') })
    sidebar.push({ text: l.extraGroup, items })
  } else {
    sidebar[0].items.push({ text: l.faq, link: p('mqtt-faq') })
  }
  return sidebar
}

// MQTT 相关内容共用同一套侧栏，避免教程页与客户端页菜单不一致
const mqttSidebarZh = buildMqttSidebar('/zh', {
  group: 'MQTT 调试',
  overview: 'MQTT 总览',
  client: 'MQTT 客户端',
  tutorial: '调试教程',
  troubleshooting: '连接与订阅排错',
  tls: 'TLS 与双向认证',
  mqtt5: 'MQTT 5.0',
  testing: '测试场景',
  compareGroup: '对比与选型',
  vsMqttx: 'MQTTX 对比',
  vsExplorer: 'MQTT Explorer 对比',
  vsMqttFx: 'MQTT.fx 对比',
  extraGroup: '平台与常见问题',
  windows: 'Windows 版',
  mac: 'macOS 版',
  linux: 'Linux 版',
  faq: '常见问题'
})

const mqttSidebarEn = buildMqttSidebar('', {
  group: 'MQTT Debugging',
  overview: 'MQTT overview',
  client: 'MQTT client',
  tutorial: 'Tutorial',
  troubleshooting: 'Troubleshooting',
  tls: 'TLS & mutual auth',
  mqtt5: 'MQTT 5.0',
  testing: 'Testing scenarios',
  compareGroup: 'Comparison',
  vsMqttx: 'vs MQTTX',
  vsExplorer: 'vs MQTT Explorer',
  vsMqttFx: 'vs MQTT.fx',
  extraGroup: 'Platforms & FAQ',
  windows: 'Windows client',
  mac: 'macOS client',
  linux: 'Linux client',
  faq: 'FAQ'
})

const mqttSidebarDe = buildMqttSidebar('/de', {
  group: 'MQTT-Debugging',
  overview: 'MQTT-Überblick',
  client: 'MQTT-Client',
  tutorial: 'Anleitung',
  troubleshooting: 'Fehlerbehebung',
  tls: 'TLS & gegenseitige Authentifizierung',
  mqtt5: 'MQTT 5.0',
  testing: 'Testszenarien',
  compareGroup: 'Vergleich',
  vsMqttx: 'vs. MQTTX',
  vsExplorer: 'vs. MQTT Explorer',
  vsMqttFx: 'vs. MQTT.fx',
  faq: 'FAQ'
})

const mqttSidebarEs = buildMqttSidebar('/es', {
  group: 'Depuración MQTT',
  overview: 'Descripción general de MQTT',
  client: 'Cliente MQTT',
  tutorial: 'Tutorial',
  troubleshooting: 'Solución de problemas',
  tls: 'TLS y autenticación mutua',
  mqtt5: 'MQTT 5.0',
  testing: 'Escenarios de prueba',
  compareGroup: 'Comparativa',
  vsMqttx: 'vs. MQTTX',
  vsExplorer: 'vs. MQTT Explorer',
  vsMqttFx: 'vs. MQTT.fx',
  faq: 'Preguntas frecuentes'
})

const mqttSidebarPtBr = buildMqttSidebar('/pt-BR', {
  group: 'Depuração MQTT',
  overview: 'Visão geral do MQTT',
  client: 'Cliente MQTT',
  tutorial: 'Tutorial',
  troubleshooting: 'Solução de problemas',
  tls: 'TLS e autenticação mútua',
  mqtt5: 'MQTT 5.0',
  testing: 'Cenários de teste',
  compareGroup: 'Comparativo',
  vsMqttx: 'vs. MQTTX',
  vsExplorer: 'vs. MQTT Explorer',
  vsMqttFx: 'vs. MQTT.fx',
  faq: 'Perguntas frequentes'
})

const mqttSidebarRu = buildMqttSidebar('/ru', {
  group: 'Отладка MQTT',
  overview: 'Обзор MQTT',
  client: 'MQTT-клиент',
  tutorial: 'Руководство',
  troubleshooting: 'Устранение неполадок',
  tls: 'TLS и взаимная аутентификация',
  mqtt5: 'MQTT 5.0',
  testing: 'Сценарии тестирования',
  compareGroup: 'Сравнение',
  vsMqttx: 'vs. MQTTX',
  vsExplorer: 'vs. MQTT Explorer',
  vsMqttFx: 'vs. MQTT.fx',
  faq: 'FAQ'
})

const mqttSidebarJa = buildMqttSidebar('/ja', {
  group: 'MQTT デバッグ',
  overview: 'MQTT デバッグガイド',
  client: 'MQTT クライアント',
  tutorial: 'MQTT チュートリアル',
  troubleshooting: 'MQTT トラブルシューティング',
  tls: 'MQTT TLS',
  mqtt5: 'MQTT 5.0',
  testing: 'MQTT テストシナリオ',
  compareGroup: '比較',
  vsMqttx: 'vs MQTTX',
  vsExplorer: 'vs MQTT Explorer',
  vsMqttFx: 'vs MQTT.fx',
  faq: 'MQTT よくある質問'
})

const compareSidebarZh = [
  {
    text: 'MQTT 客户端',
    items: [
      { text: 'MQTT 客户端对比', link: '/zh/compare/' },
      { text: 'vs MQTTX', link: '/zh/comparison-mqttx' },
      { text: 'vs MQTT Explorer', link: '/zh/compare/mqtt-explorer' },
      { text: 'vs MQTT.fx', link: '/zh/compare/mqtt-fx' }
    ]
  },
  {
    text: 'TCP/UDP 工具',
    items: [
      { text: '网络调试工具对比', link: '/zh/comparison' },
      { text: 'vs NetAssist', link: '/zh/compare/netassist' }
    ]
  }
]

const compareSidebarEn = [
  {
    text: 'MQTT clients',
    items: [
      { text: 'MQTT client comparison', link: '/compare/' },
      { text: 'vs MQTTX', link: '/comparison-mqttx' },
      { text: 'vs MQTT Explorer', link: '/compare/mqtt-explorer' },
      { text: 'vs MQTT.fx', link: '/compare/mqtt-fx' }
    ]
  },
  {
    text: 'TCP/UDP tools',
    items: [
      { text: 'Network debugging tool comparison', link: '/comparison' },
      { text: 'vs NetAssist', link: '/compare/netassist' }
    ]
  }
]

const platformSidebarZh = [
  {
    text: '平台支持',
    items: [
      { text: 'Windows 版', link: '/zh/windows-network-debug-tool' },
      { text: 'macOS 版', link: '/zh/mac-network-debug-tool' },
      { text: 'Linux 版', link: '/zh/linux-network-debug-tool' },
      { text: '下载', link: '/zh/download' }
    ]
  }
]

const platformSidebarEn = [
  {
    text: 'Platforms',
    items: [
      { text: 'Windows', link: '/windows-network-debug-tool' },
      { text: 'macOS', link: '/mac-network-debug-tool' },
      { text: 'Linux', link: '/linux-network-debug-tool' },
      { text: 'Download', link: '/download' }
    ]
  }
]

const tcpSidebarZh = [
  {
    text: 'TCP/UDP 调试',
    items: [
      { text: 'TCP 调试工具', link: '/zh/tcp-debug-tool' },
      { text: 'UDP 调试工具', link: '/zh/udp-debug-tool' },
      { text: 'Socket 调试工具', link: '/zh/socket-debug-tool' },
      { text: 'TCP 粘包处理', link: '/zh/tcp-sticky-packet' },
      { text: 'TCP/UDP 压测', link: '/zh/tcp-stress-test' },
      { text: 'Modbus TCP 调试', link: '/zh/modbus-tcp' },
      { text: '十六进制发送', link: '/zh/hex-send' },
      { text: 'UDP 广播设备发现', link: '/zh/udp-broadcast-device-discovery' }
    ]
  },
  {
    text: '学习与总览',
    items: [
      { text: '调试教程', link: '/zh/guide/tcp-udp' },
      { text: '管道编辑指南', link: '/zh/guide/pipeline' },
      { text: '全部功能', link: '/zh/features' }
    ]
  }
]

const tcpSidebarEn = [
  {
    text: 'TCP/UDP Debugging',
    items: [
      { text: 'TCP debug tool', link: '/tcp-debug-tool' },
      { text: 'UDP debug tool', link: '/udp-debug-tool' },
      { text: 'Socket debug tool', link: '/socket-debug-tool' },
      { text: 'TCP sticky packets', link: '/tcp-sticky-packet' },
      { text: 'TCP/UDP stress testing', link: '/tcp-stress-test' },
      { text: 'Modbus TCP debugging', link: '/modbus-tcp' },
      { text: 'Hex send', link: '/hex-send' },
      { text: 'UDP broadcast discovery', link: '/udp-broadcast-device-discovery' }
    ]
  },
  {
    text: 'Learn',
    items: [
      { text: 'Tutorial', link: '/guide/tcp-udp' },
      { text: 'Pipeline editor', link: '/guide/pipeline' },
      { text: 'All features', link: '/features' }
    ]
  }
]

// TCP/UDP 调试页与管道语言参考共用侧栏尾部（「学习与总览」）
const pipelineSidebarZh = [
  {
    text: '管道语言',
    items: [
      { text: '上手与配方', link: '/zh/pipeline-cookbook' },
      { text: '语言参考', link: '/zh/pipeline-language' },
      { text: '调试教程', link: '/zh/guide/tcp-udp' },
      { text: '管道编辑指南', link: '/zh/guide/pipeline' },
      { text: '全部功能', link: '/zh/features' }
    ]
  }
]

const pipelineSidebarEn = [
  {
    text: 'Pipeline language',
    items: [
      { text: 'Cookbook', link: '/pipeline-cookbook' },
      { text: 'Language reference', link: '/pipeline-language' },
      { text: 'Tutorial', link: '/guide/tcp-udp' },
      { text: 'Pipeline editor', link: '/guide/pipeline' },
      { text: 'All features', link: '/features' }
    ]
  }
]

// 各语种短标签：用于导航、侧栏与面包屑，避免在页面间复制同一套文案
const localePageLabels: Record<string, Record<string, string>> = {
  de: {
    changelog: 'Änderungsprotokoll',
    features: 'Funktionen',
    comparison: 'Vergleich von Netzwerk-Debugging-Tools',
    'compare/netassist': 'vs. NetAssist',
    'guide/index': 'Anleitung',
    'guide/tcp-udp': 'TCP/UDP-Debugging',
    'guide/pipeline': 'Pipeline-Editor',
    'pipeline-language': 'Pipeline-Sprachreferenz',
    'pipeline-cookbook': 'Pipeline-Kochbuch',
    'guide/stress': 'Lasttests',
    'tcp-debug-tool': 'TCP-Debug-Tool',
    'udp-debug-tool': 'UDP-Debug-Tool',
    'socket-debug-tool': 'Socket-Debug-Tool',
    'tcp-sticky-packet': 'TCP-Sticky-Packets',
    'tcp-stress-test': 'TCP/UDP-Lasttests',
    'modbus-tcp': 'Modbus-TCP-Debugging',
    'hex-send': 'HEX senden',
    'udp-broadcast-device-discovery': 'UDP-Broadcast-Geräteerkennung',
    'windows-network-debug-tool': 'Windows Netzwerk-Debugging-Tool',
    'mac-network-debug-tool': 'macOS Netzwerk-Debugging-Tool',
    'linux-network-debug-tool': 'Linux Netzwerk-Debugging-Tool',
    'mqtt-client-windows': 'MQTT-Client für Windows',
    'mqtt-client-mac': 'MQTT-Client für macOS',
    'mqtt-client-linux': 'MQTT-Client für Linux'
  },
  es: {
    changelog: 'Registro de cambios',
    features: 'Funciones',
    comparison: 'Comparativa de herramientas de depuración de red',
    'compare/netassist': 'vs. NetAssist',
    'guide/index': 'Guía',
    'guide/tcp-udp': 'Depuración TCP/UDP',
    'guide/pipeline': 'Guía del pipeline',
    'pipeline-language': 'Referencia del lenguaje de pipeline',
    'pipeline-cookbook': 'Recetario de pipelines',
    'guide/stress': 'Pruebas de carga',
    'tcp-debug-tool': 'Herramienta de depuración TCP',
    'udp-debug-tool': 'Herramienta de depuración UDP',
    'socket-debug-tool': 'Herramienta de depuración de sockets',
    'tcp-sticky-packet': 'Paquetes pegados TCP',
    'tcp-stress-test': 'Pruebas de carga TCP/UDP',
    'modbus-tcp': 'Depuración Modbus TCP',
    'hex-send': 'Envío hexadecimal',
    'udp-broadcast-device-discovery': 'Descubrimiento de dispositivos por difusión UDP',
    'windows-network-debug-tool': 'Herramienta de depuración de red para Windows',
    'mac-network-debug-tool': 'Herramienta de depuración de red para macOS',
    'linux-network-debug-tool': 'Herramienta de depuración de red para Linux',
    'mqtt-client-windows': 'Cliente MQTT para Windows',
    'mqtt-client-mac': 'Cliente MQTT para macOS',
    'mqtt-client-linux': 'Cliente MQTT para Linux'
  },
  'pt-BR': {
    changelog: 'Registro de alterações',
    features: 'Recursos',
    comparison: 'Comparativo de ferramentas de depuração de rede',
    'compare/netassist': 'vs. NetAssist',
    'guide/index': 'Guia',
    'guide/tcp-udp': 'Depuração TCP/UDP',
    'guide/pipeline': 'Editor de pipeline',
    'pipeline-language': 'Referência da linguagem de pipeline',
    'pipeline-cookbook': 'Receitas de pipeline',
    'guide/stress': 'Testes de carga',
    'tcp-debug-tool': 'Ferramenta de depuração TCP',
    'udp-debug-tool': 'Ferramenta de depuração UDP',
    'socket-debug-tool': 'Ferramenta de depuração de socket',
    'tcp-sticky-packet': 'Sticky packets TCP',
    'tcp-stress-test': 'Teste de carga TCP/UDP',
    'modbus-tcp': 'Depuração Modbus TCP',
    'hex-send': 'Envio hexadecimal',
    'udp-broadcast-device-discovery': 'Descoberta de dispositivos por broadcast UDP',
    'windows-network-debug-tool': 'Ferramenta de depuração de rede para Windows',
    'mac-network-debug-tool': 'Ferramenta de depuração de rede para macOS',
    'linux-network-debug-tool': 'Ferramenta de depuração de rede para Linux',
    'mqtt-client-windows': 'Cliente MQTT para Windows',
    'mqtt-client-mac': 'Cliente MQTT para macOS',
    'mqtt-client-linux': 'Cliente MQTT para Linux'
  },
  ru: {
    changelog: 'История изменений',
    features: 'Возможности',
    comparison: 'Сравнение инструментов отладки сети',
    'compare/netassist': 'vs. NetAssist',
    'guide/index': 'Руководство',
    'guide/tcp-udp': 'Отладка TCP/UDP',
    'guide/pipeline': 'Редактор пайплайна',
    'pipeline-language': 'Справочник по языку пайплайна',
    'pipeline-cookbook': 'Рецепты пайплайна',
    'guide/stress': 'Нагрузочное тестирование',
    'tcp-debug-tool': 'TCP-отладчик',
    'udp-debug-tool': 'UDP-отладчик',
    'socket-debug-tool': 'Socket-отладчик',
    'tcp-sticky-packet': '«Склейка» пакетов TCP',
    'tcp-stress-test': 'Нагрузочное тестирование TCP/UDP',
    'modbus-tcp': 'Отладка Modbus TCP',
    'hex-send': 'HEX-отправка',
    'udp-broadcast-device-discovery': 'Поиск устройств по UDP-широковещанию',
    'windows-network-debug-tool': 'Сетевой отладчик для Windows',
    'mac-network-debug-tool': 'Сетевой отладчик для macOS',
    'linux-network-debug-tool': 'Сетевой отладчик для Linux',
    'mqtt-client-windows': 'MQTT-клиент для Windows',
    'mqtt-client-mac': 'MQTT-клиент для macOS',
    'mqtt-client-linux': 'MQTT-клиент для Linux'
  },
  ja: {
    changelog: '更新履歴',
    features: '機能',
    comparison: 'ネットワーク診断ツール比較',
    'compare/netassist': 'vs NetAssist',
    'guide/index': 'ガイド',
    'guide/tcp-udp': 'TCP/UDP デバッグ',
    'guide/pipeline': 'パイプラインエディタ',
    'pipeline-language': 'パイプライン言語リファレンス',
    'pipeline-cookbook': 'パイプラインのレシピ',
    'guide/stress': '負荷テスト',
    'tcp-debug-tool': 'TCP デバッグツール',
    'udp-debug-tool': 'UDP デバッグツール',
    'socket-debug-tool': 'Socket デバッグツール',
    'tcp-sticky-packet': 'TCP 粘着パケット',
    'tcp-stress-test': 'TCP/UDP 負荷テスト',
    'modbus-tcp': 'Modbus TCP デバッグ',
    'hex-send': 'HEX 送信',
    'udp-broadcast-device-discovery': 'UDP ブロードキャストによるデバイス検出',
    'windows-network-debug-tool': 'Windows ネットワーク診断ツール',
    'mac-network-debug-tool': 'macOS ネットワーク診断ツール',
    'linux-network-debug-tool': 'Linux ネットワーク診断ツール',
    'mqtt-client-windows': 'Windows 版 MQTT クライアント',
    'mqtt-client-mac': 'macOS 版 MQTT クライアント',
    'mqtt-client-linux': 'Linux 版 MQTT クライアント',
    mqtt: 'MQTT デバッグガイド',
    'guide/mqtt': 'MQTT デバッグ',
    'mqtt-tls': 'MQTT TLS',
    'mqtt-faq': 'MQTT よくある質問',
    'mqtt-troubleshooting': 'MQTT トラブルシューティング',
    'mqtt-5': 'MQTT 5.0',
    'mqtt-testing': 'MQTT テストシナリオ',
    'comparison-mqttx': 'vs MQTTX',
    'compare/index': 'MQTT クライアント比較',
    'compare/mqtt-explorer': 'MQTT Explorer 比較',
    'compare/mqtt-fx': 'MQTT.fx 比較'
  }
}

// 导航/侧栏分组标题
const localeChrome: Record<string, { platforms: string; compare: string; learn: string }> = {
  de: { platforms: 'Plattformen', compare: 'Vergleich', learn: 'Lernen' },
  es: { platforms: 'Plataformas', compare: 'Comparativa', learn: 'Aprender' },
  'pt-BR': { platforms: 'Plataformas', compare: 'Comparativo', learn: 'Aprender' },
  ru: { platforms: 'Платформы', compare: 'Сравнение', learn: 'Обучение' },
  ja: { platforms: 'プラットフォーム', compare: '比較', learn: '学習' }
}

const localeMqttSidebars: Record<string, ReturnType<typeof buildMqttSidebar>> = {
  de: mqttSidebarDe,
  es: mqttSidebarEs,
  'pt-BR': mqttSidebarPtBr,
  ru: mqttSidebarRu,
  ja: mqttSidebarJa
}

// 暂不参与搜索索引的语种：内容尚未达到独立索引质量，页面保留可访问但不提交收录
const noindexLocales = ['ja', 'de', 'ru', 'pt-BR', 'es']
// sitemap 中需要剔除的路径前缀：/en/ 是重定向存根，其余为上面的低优先级语种
const noindexPathPrefixes = ['/en/', ...noindexLocales.map((code) => `/${code}/`)]
const isNoindexPath = (pathname: string) =>
  noindexPathPrefixes.some((prefix) => pathname.startsWith(prefix))
// VitePress 传入的 url 可能是站内路径（无前导 /），也可能带 hostname
const sitemapPathname = (url: string) => {
  const p = url.startsWith('http') ? new URL(url).pathname : url
  return p.startsWith('/') ? p : `/${p}`
}

// 取本地化短名称：优先语种标签，其次 pageNames，最后英文
const labelFor = (code: LocaleCode, key: string) =>
  localePageLabels[code]?.[key] ?? pageNames[key]?.[code] ?? pageNames[key]?.en ?? key

// guide/index → /xx/guide/，compare/index → /xx/compare/
const pageLink = (prefix: string, key: string) =>
  key.endsWith('/index') ? `${prefix}/${key.slice(0, -6)}` : `${prefix}/${key}`

const buildLocaleNav = (prefix: string, code: LocaleCode) => {
  const l = (key: string) => labelFor(code, key)
  const p = (key: string) => pageLink(prefix, key)
  const items = (keys: string[]) => keys.map((key) => ({ text: l(key), link: p(key) }))
  return [
    { text: localeList.find((x) => x.code === code)?.home ?? 'Home', link: `${prefix}/` },
    {
      text: localeChrome[code].platforms,
      items: items([
        'windows-network-debug-tool',
        'mac-network-debug-tool',
        'linux-network-debug-tool'
      ])
    },
    {
      text: 'TCP/UDP',
      items: items([
        'tcp-debug-tool',
        'udp-debug-tool',
        'socket-debug-tool',
        'tcp-sticky-packet',
        'tcp-stress-test',
        'modbus-tcp',
        'hex-send',
        'udp-broadcast-device-discovery',
        'guide/tcp-udp',
        'features'
      ])
    },
    {
      text: 'MQTT',
      items: items([
        'mqtt',
        'mqtt-client',
        'guide/mqtt',
        'mqtt-troubleshooting',
        'mqtt-tls',
        'mqtt-5',
        'mqtt-testing',
        'comparison-mqttx',
        'compare/mqtt-explorer',
        'compare/mqtt-fx',
        'mqtt-faq'
      ])
    },
    {
      text: localeChrome[code].compare,
      items: items(['compare/index', 'compare/netassist', 'comparison', 'comparison-mqttx'])
    },
    { text: l('faq'), link: p('faq') },
    { text: l('guide/index'), link: p('guide/index') },
    { text: l('download'), link: p('download') },
    { text: l('changelog'), link: p('changelog') }
  ]
}

const buildLocaleSidebars = (prefix: string, code: LocaleCode) => {
  const l = (key: string) => labelFor(code, key)
  const p = (key: string) => pageLink(prefix, key)
  const items = (keys: string[]) => keys.map((key) => ({ text: l(key), link: p(key) }))
  const tool = [
    {
      text: 'TCP/UDP',
      items: items([
        'tcp-debug-tool',
        'udp-debug-tool',
        'socket-debug-tool',
        'tcp-sticky-packet',
        'tcp-stress-test',
        'modbus-tcp',
        'hex-send',
        'udp-broadcast-device-discovery'
      ])
    },
    { text: localeChrome[code].learn, items: items(['guide/tcp-udp', 'guide/pipeline', 'pipeline-cookbook', 'pipeline-language', 'features']) }
  ]
  const platform = [
    {
      text: localeChrome[code].platforms,
      items: items([
        'windows-network-debug-tool',
        'mac-network-debug-tool',
        'linux-network-debug-tool',
        'download'
      ])
    }
  ]
  const compare = [
    {
      text: l('compare/index'),
      items: items([
        'compare/index',
        'comparison-mqttx',
        'compare/mqtt-explorer',
        'compare/mqtt-fx'
      ])
    },
    { text: 'TCP/UDP', items: items(['comparison', 'compare/netassist']) }
  ]
  const guide = [
    {
      text: l('guide/index'),
      items: items(['guide/index', 'guide/mqtt', 'guide/tcp-udp', 'guide/stress'])
    }
  ]
  const mqtt = localeMqttSidebars[code]
  return {
    [`${prefix}/mqtt`]: mqtt,
    [`${prefix}/guide/mqtt`]: mqtt,
    [`${prefix}/compare/`]: compare,
    [`${prefix}/comparison-mqttx`]: compare,
    [`${prefix}/comparison`]: compare,
    [`${prefix}/compare/mqtt-explorer`]: mqtt,
    [`${prefix}/compare/mqtt-fx`]: mqtt,
    [`${prefix}/compare/netassist`]: compare,
    [`${prefix}/windows-network-debug-tool`]: platform,
    [`${prefix}/mac-network-debug-tool`]: platform,
    [`${prefix}/linux-network-debug-tool`]: platform,
    [`${prefix}/tcp-debug-tool`]: tool,
    [`${prefix}/udp-debug-tool`]: tool,
    [`${prefix}/socket-debug-tool`]: tool,
    [`${prefix}/tcp-sticky-packet`]: tool,
    [`${prefix}/tcp-stress-test`]: tool,
    [`${prefix}/modbus-tcp`]: tool,
    [`${prefix}/hex-send`]: tool,
    [`${prefix}/udp-broadcast-device-discovery`]: tool,
    [`${prefix}/guide/`]: guide
  }
}

// https://vitepress.dev/zh/reference/site-config
export default defineConfig({
  title: 'NetAssistant',
  base,
  // 基于 git 提交时间生成页面更新时间，供主题展示与 sitemap <lastmod> 使用
  lastUpdated: true,
  // 正式域名（Cloudflare Pages）会把 *.html 308 重定向到无后缀地址，GitHub Pages 两种都可访问；
  // 统一使用无后缀地址，避免站内链接、sitemap 与 canonical 出现「canonical 指向重定向」的冲突信号
  cleanUrls: true,
  // 根目录的 pipeline-language.md / pipeline-cookbook.md 是中文真源（供应用内嵌与 Rust 守卫测试），
  // 不作为独立站点页面直接发布；英文站路由改由对应的 .en.md 提供，中文站通过 docs/zh 的 @include 包装。
  srcExclude: ['pipeline-language.md', 'pipeline-cookbook.md'],
  rewrites: {
    'pipeline-language.en.md': 'pipeline-language.md',
    'pipeline-cookbook.en.md': 'pipeline-cookbook.md'
  },
  // 只提交需要被索引的语种；重定向存根与暂不索引的语种不进 sitemap
  sitemap: {
    hostname: siteUrl,
    transformItems: (items) =>
      items
        .filter((item) => !isNoindexPath(sitemapPathname(item.url)))
        // 剔除条目内的 hreflang 备用链接，避免又间接把 noindex 页面提交给搜索引擎
        .map((item) =>
          item.links
            ? {
                ...item,
                links: item.links.filter((link) => !isNoindexPath(sitemapPathname(link.url)))
              }
            : item
        )
  },
  head: [
    ['link', { rel: 'icon', type: 'image/png', href: `${base}logo.png` }],
    ['meta', { property: 'og:site_name', content: 'NetAssistant' }],
    ['meta', { property: 'og:type', content: 'website' }],
    ['meta', { name: 'baidu-site-verification', content: 'codeva-HEUClUqDkM' }]
  ],
  // 为每个页面生成 canonical、hreflang、OG/Twitter 元数据与缺失的结构化数据
  transformPageData(pageData, ctx) {
    const { relativePath } = pageData
    // 旧 /en/ 地址现为重定向存根页，不生成 SEO 元数据（实际跳转由 Cloudflare _redirects 308 完成）
    if (relativePath.startsWith('en/')) {
      // 兜底：万一被其他托管方式直接暴露，也不让存根页进入索引
      pageData.frontmatter.head ??= []
      pageData.frontmatter.head.push(['meta', { name: 'robots', content: 'noindex, follow' }])
      return
    }
    const toUrl = (p: string) =>
      `${siteUrl}/${p}`.replace(/index\.md$/, '').replace(/\.md$/, '')
    // 对应语言页面是否存在，避免 hreflang 指向不存在的地址
    const pageExists = (p: string) => fs.existsSync(path.join(ctx.siteConfig.srcDir, p))
    // 当前页面所属语言：带目录前缀的走对应语言，根目录视为英文
    const locale =
      localeList.find((l) => l.dir && relativePath.startsWith(`${l.dir}/`)) ?? localeList[0]
    // 低优先级语种：页面照常可访问，但不参与搜索索引，避免近重复译文拖累整站质量信号
    const localeNoindex = noindexLocales.includes(locale.code)
    const localePath = (key: string) => (locale.dir ? `${locale.dir}/${key}` : key)
    const pathKey = (locale.dir ? relativePath.slice(locale.dir.length + 1) : relativePath).replace(
      /\.md$/,
      ''
    )
    const canonicalUrl = toUrl(relativePath)
    const homeUrl = `${siteUrl}/${locale.dir ? `${locale.dir}/` : ''}`
    const isHome = pathKey === 'index'
    const rawTitle = pageData.frontmatter.title || pageData.title || 'NetAssistant'
    // 与 VitePress 内部 createTitle 使用同一套规则，避免 <title> 与 og:title 不一致
    const titleTemplate = pageData.frontmatter.titleTemplate
    const pageTitle =
      typeof titleTemplate === 'string' && titleTemplate.includes(':title')
        ? titleTemplate.replace(/:title/g, rawTitle)
        : titleTemplate === false
          ? rawTitle
          : `${rawTitle} | NetAssistant`
    const description = pageData.frontmatter.description || defaultDescription[locale.code]
    const inLanguage = locale.hreflang

    // 只为真实存在、且参与索引的翻译页面生成 hreflang 与 og:locale:alternate
    const existingLocales = localeList.filter(
      (l) =>
        !noindexLocales.includes(l.code) && pageExists(`${l.dir ? `${l.dir}/` : ''}${pathKey}.md`)
    )
    const alternates: any[] = []
    for (const l of existingLocales) {
      alternates.push([
        'link',
        {
          rel: 'alternate',
          hreflang: l.hreflang,
          href: toUrl(`${l.dir ? `${l.dir}/` : ''}${pathKey}.md`)
        }
      ])
    }
    // x-default 优先英文（根目录），其次中文，再次任意已有语言
    const xDefault =
      existingLocales.find((l) => l.code === 'en') ??
      existingLocales.find((l) => l.code === 'zh') ??
      existingLocales[0]
    if (xDefault) {
      alternates.push([
        'link',
        {
          rel: 'alternate',
          hreflang: 'x-default',
          href: toUrl(`${xDefault.dir ? `${xDefault.dir}/` : ''}${pathKey}.md`)
        }
      ])
    }

    pageData.frontmatter.head ??= []
    if (localeNoindex) {
      pageData.frontmatter.head.push(['meta', { name: 'robots', content: 'noindex, follow' }])
    }
    pageData.frontmatter.head.push(
      ['link', { rel: 'canonical', href: canonicalUrl }],
      ...alternates,
      ['meta', { property: 'og:title', content: pageTitle }],
      ['meta', { property: 'og:description', content: description }],
      ['meta', { property: 'og:url', content: canonicalUrl }],
      ['meta', { property: 'og:locale', content: locale.ogLocale }],
      ...existingLocales
        .filter((l) => l.code !== locale.code)
        .map((l) => ['meta', { property: 'og:locale:alternate', content: l.ogLocale }]),
      ['meta', { property: 'og:image', content: ogImage }],
      ['meta', { property: 'og:image:width', content: '1200' }],
      ['meta', { property: 'og:image:height', content: '630' }],
      ['meta', { name: 'twitter:card', content: 'summary_large_image' }],
      ['meta', { name: 'twitter:title', content: pageTitle }],
      ['meta', { name: 'twitter:description', content: description }],
      ['meta', { name: 'twitter:image', content: ogImage }]
    )

    // 按类型补齐：手写 FAQPage 不再导致面包屑与文章结构化数据被整体跳过
    const manualJson = JSON.stringify(pageData.frontmatter.head)
    const hasJsonLd = manualJson.includes('application/ld+json')
    const hasBreadcrumb = manualJson.includes('"BreadcrumbList"')
    const hasArticleOrApp = /"(TechArticle|Article|BlogPosting|SoftwareApplication)"/.test(manualJson)
    if (isHome) {
      // 首页手写优先，避免 SoftwareApplication 被声明两次
      if (!hasJsonLd) {
        pageData.frontmatter.head.push([
          'script',
          { type: 'application/ld+json' },
          JSON.stringify({
            '@context': 'https://schema.org',
            '@graph': [
              {
                '@type': 'WebSite',
                '@id': `${homeUrl}#website`,
                name: 'NetAssistant',
                url: homeUrl,
                description,
                inLanguage
              },
              {
                '@type': 'SoftwareApplication',
                '@id': `${homeUrl}#software`,
                name: 'NetAssistant',
                url: homeUrl,
                downloadUrl: 'https://github.com/SunJary/NetAssistant/releases',
                sameAs: 'https://github.com/SunJary/NetAssistant',
                license: 'https://www.apache.org/licenses/LICENSE-2.0',
                description,
                applicationCategory: 'DeveloperApplication',
                operatingSystem: 'Windows, macOS, Linux',
                inLanguage,
                offers: { '@type': 'Offer', price: '0', priceCurrency: 'USD' }
              }
            ]
          })
        ])
      }
    } else {
      const graph: Record<string, unknown>[] = []
      if (!hasArticleOrApp) {
        if (pathKey === 'features' || pathKey === 'download') {
          graph.push({
            '@type': 'SoftwareApplication',
            name: 'NetAssistant',
            url: canonicalUrl,
            description,
            applicationCategory: 'DeveloperApplication',
            operatingSystem: 'Windows, macOS, Linux',
            inLanguage,
            offers: { '@type': 'Offer', price: '0', priceCurrency: 'USD' }
          })
        } else {
          graph.push({
            '@type': 'TechArticle',
            headline: rawTitle,
            description,
            url: canonicalUrl,
            inLanguage,
            isPartOf: { '@type': 'WebSite', name: 'NetAssistant', url: `${siteUrl}/` }
          })
        }
      }

      if (!hasBreadcrumb) {
        const items: Record<string, unknown>[] = [
          {
            '@type': 'ListItem',
            position: 1,
            name: locale.home,
            item: homeUrl
          }
        ]
        const nameOf = (key: string) =>
          localePageLabels[locale.code]?.[key] ??
          pageNames[key]?.[locale.code] ??
          pageNames[key]?.en ??
          rawTitle
        const parentKey = breadcrumbParents[pathKey]
        if (parentKey && pageExists(`${localePath(parentKey)}.md`)) {
          items.push({
            '@type': 'ListItem',
            position: 2,
            name: nameOf(parentKey),
            item: toUrl(`${localePath(parentKey)}.md`)
          })
          items.push({ '@type': 'ListItem', position: 3, name: nameOf(pathKey), item: canonicalUrl })
        } else if (
          pathKey.startsWith('guide/') &&
          pathKey !== 'guide/index' &&
          pageExists(`${localePath('guide/index')}.md`)
        ) {
          items.push({
            '@type': 'ListItem',
            position: 2,
            name: nameOf('guide/index'),
            item: toUrl(`${localePath('guide/index')}.md`)
          })
          items.push({ '@type': 'ListItem', position: 3, name: nameOf(pathKey), item: canonicalUrl })
        } else {
          items.push({ '@type': 'ListItem', position: 2, name: nameOf(pathKey), item: canonicalUrl })
        }
        if (items.length > 1) {
          graph.push({ '@type': 'BreadcrumbList', itemListElement: items })
        }
      }

      if (graph.length > 0) {
        pageData.frontmatter.head.push([
          'script',
          { type: 'application/ld+json' },
          JSON.stringify({ '@context': 'https://schema.org', '@graph': graph })
        ])
      }
    }
  },
  locales: {
    root: {
      label: 'English',
      lang: 'en-US',
      description:
        'A high-performance cross-platform network debugging tool built with Rust, available for Windows, Linux and macOS on x64 and ARM64, featuring TCP/UDP client & server, multiple decoders, message management and TCP/UDP stress testing.',
      themeConfig: {
        logo: '/logo.png',
        nav: [
          { text: 'Home', link: '/' },
          {
            text: 'Platforms',
            items: [
              { text: 'Windows Network Debugging Tool', link: '/windows-network-debug-tool' },
              { text: 'Mac Network Debugging Tool', link: '/mac-network-debug-tool' },
              { text: 'Linux Network Debugging Tool', link: '/linux-network-debug-tool' }
            ]
          },
          {
            text: 'TCP/UDP',
            items: [
              { text: 'TCP debug tool', link: '/tcp-debug-tool' },
              { text: 'UDP debug tool', link: '/udp-debug-tool' },
              { text: 'Socket debug tool', link: '/socket-debug-tool' },
              { text: 'TCP sticky packets', link: '/tcp-sticky-packet' },
              { text: 'TCP/UDP stress testing', link: '/tcp-stress-test' },
              { text: 'Modbus TCP debugging', link: '/modbus-tcp' },
              { text: 'Hex send', link: '/hex-send' },
              { text: 'UDP broadcast discovery', link: '/udp-broadcast-device-discovery' },
              { text: 'Tutorial', link: '/guide/tcp-udp' },
              { text: 'All features', link: '/features' }
            ]
          },
          {
            text: 'MQTT',
            items: [
              { text: 'MQTT overview', link: '/mqtt' },
              { text: 'MQTT client', link: '/mqtt-client' },
              { text: 'Tutorial', link: '/guide/mqtt' },
              { text: 'Troubleshooting', link: '/mqtt-troubleshooting' },
              { text: 'TLS & mutual auth', link: '/mqtt-tls' },
              { text: 'MQTT 5.0', link: '/mqtt-5' },
              { text: 'Testing scenarios', link: '/mqtt-testing' },
              { text: 'vs MQTTX', link: '/comparison-mqttx' },
              { text: 'vs MQTT Explorer', link: '/compare/mqtt-explorer' },
              { text: 'vs MQTT.fx', link: '/compare/mqtt-fx' },
              { text: 'Windows client', link: '/mqtt-client-windows' },
              { text: 'macOS client', link: '/mqtt-client-mac' },
              { text: 'Linux client', link: '/mqtt-client-linux' },
              { text: 'FAQ', link: '/mqtt-faq' }
            ]
          },
          {
            text: 'Compare',
            items: [
              { text: 'MQTT client comparison', link: '/compare/' },
              { text: 'vs NetAssist', link: '/compare/netassist' },
              { text: 'Network debugging tool comparison', link: '/comparison' },
              { text: 'vs MQTTX', link: '/comparison-mqttx' }
            ]
          },
          { text: 'FAQ', link: '/faq' },
          { text: 'Guide', link: '/guide/' },
          { text: 'Pipeline language', link: '/pipeline-language' },
          { text: 'Download', link: '/download' },
          { text: 'Changelog', link: '/changelog' }
        ],
        sidebar: {
          '/mqtt': mqttSidebarEn,
          '/guide/mqtt': mqttSidebarEn,
          '/compare/': compareSidebarEn,
          '/comparison-mqttx': compareSidebarEn,
          '/comparison': compareSidebarEn,
          '/windows-network-debug-tool': platformSidebarEn,
          '/mac-network-debug-tool': platformSidebarEn,
          '/linux-network-debug-tool': platformSidebarEn,
          '/tcp-debug-tool': tcpSidebarEn,
          '/udp-debug-tool': tcpSidebarEn,
          '/socket-debug-tool': tcpSidebarEn,
          '/tcp-sticky-packet': tcpSidebarEn,
          '/tcp-stress-test': tcpSidebarEn,
          '/modbus-tcp': tcpSidebarEn,
          '/hex-send': tcpSidebarEn,
          '/udp-broadcast-device-discovery': tcpSidebarEn,
          '/pipeline-language': pipelineSidebarEn,
          '/guide/': [
            {
              text: 'Guide',
              items: [
                { text: 'Getting Started', link: '/guide/' },
                { text: 'MQTT Debugging', link: '/guide/mqtt' },
                { text: 'TCP/UDP Debugging', link: '/guide/tcp-udp' },
                { text: 'Stress Testing', link: '/guide/stress' }
              ]
            }
          ]
        },
        socialLinks: [
          { icon: 'github', link: 'https://github.com/SunJary/NetAssistant' }
        ],
        search: {
          provider: 'local'
        },
        outline: { level: [2, 3] },
        lastUpdated: { text: 'Last updated' },
        footer: {
          message: 'Released under the Apache-2.0 License',
          copyright: 'Copyright © 2026 SunJary'
        }
      }
    },
    zh: {
      label: '简体中文',
      lang: 'zh-CN',
      link: '/zh/',
      description:
        '基于 Rust 构建的高性能跨平台网络调试工具，支持 Windows、Linux、macOS（x64 / ARM64），涵盖 TCP/UDP 客户端与服务端、多种解码器、消息管理与高并发压力测试。',
      themeConfig: {
        logo: '/logo.png',
        nav: [
          { text: '首页', link: '/zh/' },
          {
            text: '平台',
            items: [
              { text: 'Windows 网络调试助手', link: '/zh/windows-network-debug-tool' },
              { text: 'macOS 网络调试助手', link: '/zh/mac-network-debug-tool' },
              { text: 'Linux 网络调试助手', link: '/zh/linux-network-debug-tool' }
            ]
          },
          {
            text: 'TCP/UDP',
            items: [
              { text: 'TCP 调试工具', link: '/zh/tcp-debug-tool' },
              { text: 'UDP 调试工具', link: '/zh/udp-debug-tool' },
              { text: 'Socket 调试工具', link: '/zh/socket-debug-tool' },
              { text: 'TCP 粘包处理', link: '/zh/tcp-sticky-packet' },
              { text: 'TCP/UDP 压测', link: '/zh/tcp-stress-test' },
              { text: 'Modbus TCP 调试', link: '/zh/modbus-tcp' },
              { text: '十六进制发送', link: '/zh/hex-send' },
              { text: 'UDP 广播设备发现', link: '/zh/udp-broadcast-device-discovery' },
              { text: '调试教程', link: '/zh/guide/tcp-udp' },
              { text: '全部功能', link: '/zh/features' }
            ]
          },
          {
            text: 'MQTT',
            items: [
              { text: 'MQTT 总览', link: '/zh/mqtt' },
              { text: 'MQTT 客户端', link: '/zh/mqtt-client' },
              { text: '调试教程', link: '/zh/guide/mqtt' },
              { text: '连接与订阅排错', link: '/zh/mqtt-troubleshooting' },
              { text: 'TLS 与双向认证', link: '/zh/mqtt-tls' },
              { text: 'MQTT 5.0', link: '/zh/mqtt-5' },
              { text: '测试场景', link: '/zh/mqtt-testing' },
              { text: 'vs MQTTX', link: '/zh/comparison-mqttx' },
              { text: 'vs MQTT Explorer', link: '/zh/compare/mqtt-explorer' },
              { text: 'vs MQTT.fx', link: '/zh/compare/mqtt-fx' },
              { text: 'Windows 版', link: '/zh/mqtt-client-windows' },
              { text: 'macOS 版', link: '/zh/mqtt-client-mac' },
              { text: 'Linux 版', link: '/zh/mqtt-client-linux' },
              { text: '常见问题', link: '/zh/mqtt-faq' }
            ]
          },
          {
            text: '对比',
            items: [
              { text: 'MQTT 客户端对比', link: '/zh/compare/' },
              { text: 'vs NetAssist（网络调试助手）', link: '/zh/compare/netassist' },
              { text: '网络调试工具对比', link: '/zh/comparison' },
              { text: 'vs MQTTX', link: '/zh/comparison-mqttx' }
            ]
          },
          { text: '常见问题', link: '/zh/faq' },
          { text: '使用指南', link: '/zh/guide/' },
          { text: '管道语言', link: '/zh/pipeline-language' },
          { text: '下载', link: '/zh/download' },
          { text: '更新日志', link: '/zh/changelog' }
        ],
        sidebar: {
          '/zh/mqtt': mqttSidebarZh,
          '/zh/guide/mqtt': mqttSidebarZh,
          '/zh/compare/': compareSidebarZh,
          '/zh/comparison-mqttx': compareSidebarZh,
          '/zh/comparison': compareSidebarZh,
          '/zh/windows-network-debug-tool': platformSidebarZh,
          '/zh/mac-network-debug-tool': platformSidebarZh,
          '/zh/linux-network-debug-tool': platformSidebarZh,
          '/zh/tcp-debug-tool': tcpSidebarZh,
          '/zh/udp-debug-tool': tcpSidebarZh,
          '/zh/socket-debug-tool': tcpSidebarZh,
          '/zh/tcp-sticky-packet': tcpSidebarZh,
          '/zh/tcp-stress-test': tcpSidebarZh,
          '/zh/modbus-tcp': tcpSidebarZh,
          '/zh/hex-send': tcpSidebarZh,
          '/zh/udp-broadcast-device-discovery': tcpSidebarZh,
          '/zh/pipeline-language': pipelineSidebarZh,
          '/zh/guide/': [
            {
              text: '使用指南',
              items: [
                { text: '快速上手', link: '/zh/guide/' },
                { text: 'MQTT 调试', link: '/zh/guide/mqtt' },
                { text: 'TCP/UDP 调试', link: '/zh/guide/tcp-udp' },
                { text: '压力测试', link: '/zh/guide/stress' }
              ]
            }
          ]
        },
        socialLinks: [
          { icon: 'github', link: 'https://github.com/SunJary/NetAssistant' }
        ],
        search: {
          provider: 'local',
          options: {
            translations: {
              button: { buttonText: '搜索文档', buttonAriaLabel: '搜索文档' },
              modal: {
                noResultsText: '未找到相关结果',
                resetButtonTitle: '清除查询条件',
                footer: { selectText: '选择', navigateText: '切换', closeText: '关闭' }
              }
            }
          }
        },
        outline: { level: [2, 3] },
        lastUpdated: { text: '最后更新于' },
        footer: {
          message: '基于 Apache-2.0 许可证发布',
          copyright: 'Copyright © 2026 SunJary'
        }
      }
    },
    ja: {
      label: '日本語',
      lang: 'ja-JP',
      link: '/ja/',
      description: defaultDescription.ja,
      themeConfig: {
        logo: '/logo.png',
        nav: buildLocaleNav('/ja', 'ja'),
        sidebar: buildLocaleSidebars('/ja', 'ja'),
        socialLinks: [{ icon: 'github', link: 'https://github.com/SunJary/NetAssistant' }],
        search: {
          provider: 'local',
          options: {
            translations: {
              button: { buttonText: '検索', buttonAriaLabel: '検索' },
              modal: {
                noResultsText: '該当する結果が見つかりません',
                resetButtonTitle: '検索条件をクリア',
                footer: { selectText: '選択', navigateText: '移動', closeText: '閉じる' }
              }
            }
          }
        },
        outline: { level: [2, 3] },
        lastUpdated: { text: '最終更新:' },
        footer: {
          message: 'Apache-2.0 ライセンスで公開',
          copyright: 'Copyright © 2026 SunJary'
        }
      }
    },
    de: {
      label: 'Deutsch',
      lang: 'de-DE',
      link: '/de/',
      description: defaultDescription.de,
      themeConfig: {
        logo: '/logo.png',
        nav: buildLocaleNav('/de', 'de'),
        sidebar: buildLocaleSidebars('/de', 'de'),
        socialLinks: [{ icon: 'github', link: 'https://github.com/SunJary/NetAssistant' }],
        search: {
          provider: 'local',
          options: {
            translations: {
              button: { buttonText: 'Suchen', buttonAriaLabel: 'Dokumentation durchsuchen' },
              modal: {
                noResultsText: 'Keine Ergebnisse gefunden',
                resetButtonTitle: 'Suche zurücksetzen',
                footer: { selectText: 'Auswählen', navigateText: 'Navigieren', closeText: 'Schließen' }
              }
            }
          }
        },
        outline: { level: [2, 3] },
        lastUpdated: { text: 'Zuletzt aktualisiert:' },
        footer: {
          message: 'Veröffentlicht unter der Apache-2.0-Lizenz',
          copyright: 'Copyright © 2026 SunJary'
        }
      }
    },
    ru: {
      label: 'Русский',
      lang: 'ru-RU',
      link: '/ru/',
      description: defaultDescription.ru,
      themeConfig: {
        logo: '/logo.png',
        nav: buildLocaleNav('/ru', 'ru'),
        sidebar: buildLocaleSidebars('/ru', 'ru'),
        socialLinks: [{ icon: 'github', link: 'https://github.com/SunJary/NetAssistant' }],
        search: {
          provider: 'local',
          options: {
            translations: {
              button: { buttonText: 'Поиск', buttonAriaLabel: 'Поиск по документации' },
              modal: {
                noResultsText: 'Ничего не найдено',
                resetButtonTitle: 'Сбросить поиск',
                footer: { selectText: 'Выбрать', navigateText: 'Перейти', closeText: 'Закрыть' }
              }
            }
          }
        },
        outline: { level: [2, 3] },
        lastUpdated: { text: 'Обновлено:' },
        footer: {
          message: 'Лицензия Apache-2.0',
          copyright: 'Copyright © 2026 SunJary'
        }
      }
    },
    'pt-BR': {
      label: 'Português (Brasil)',
      lang: 'pt-BR',
      link: '/pt-BR/',
      description: defaultDescription['pt-BR'],
      themeConfig: {
        logo: '/logo.png',
        nav: buildLocaleNav('/pt-BR', 'pt-BR'),
        sidebar: buildLocaleSidebars('/pt-BR', 'pt-BR'),
        socialLinks: [{ icon: 'github', link: 'https://github.com/SunJary/NetAssistant' }],
        search: {
          provider: 'local',
          options: {
            translations: {
              button: { buttonText: 'Pesquisar', buttonAriaLabel: 'Pesquisar na documentação' },
              modal: {
                noResultsText: 'Nenhum resultado encontrado',
                resetButtonTitle: 'Limpar pesquisa',
                footer: { selectText: 'Selecionar', navigateText: 'Navegar', closeText: 'Fechar' }
              }
            }
          }
        },
        outline: { level: [2, 3] },
        lastUpdated: { text: 'Última atualização:' },
        footer: {
          message: 'Licenciado sob a Apache-2.0',
          copyright: 'Copyright © 2026 SunJary'
        }
      }
    },
    es: {
      label: 'Español',
      lang: 'es-ES',
      link: '/es/',
      description: defaultDescription.es,
      themeConfig: {
        logo: '/logo.png',
        nav: buildLocaleNav('/es', 'es'),
        sidebar: buildLocaleSidebars('/es', 'es'),
        socialLinks: [{ icon: 'github', link: 'https://github.com/SunJary/NetAssistant' }],
        search: {
          provider: 'local',
          options: {
            translations: {
              button: { buttonText: 'Buscar', buttonAriaLabel: 'Buscar en la documentación' },
              modal: {
                noResultsText: 'No se encontraron resultados',
                resetButtonTitle: 'Borrar búsqueda',
                footer: { selectText: 'Seleccionar', navigateText: 'Navegar', closeText: 'Cerrar' }
              }
            }
          }
        },
        outline: { level: [2, 3] },
        lastUpdated: { text: 'Última actualización:' },
        footer: {
          message: 'Publicado bajo la licencia Apache-2.0',
          copyright: 'Copyright © 2026 SunJary'
        }
      }
    }
  }
})
