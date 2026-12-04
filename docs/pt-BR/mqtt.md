---
title: "Guia de depuração MQTT: tutorial, TLS, 5.0 e solução de problemas"
description: "Guia de depuração MQTT do NetAssistant: conecte-se a um broker, assine e publique, configure TLS, teste sessões MQTT 5.0 e QoS/retain/última vontade, e resolva falhas de conexão."
---

# Guia de depuração MQTT: da conexão à solução de problemas

Esta página organiza o conteúdo de MQTT por tarefa. Se você está começando, vá para o início rápido; se já consegue conectar mas tem problemas com mensagens ou certificados, vá direto para solução de problemas e TLS; se está escolhendo uma ferramenta, veja a visão geral comparativa.

## Início rápido

1. [Baixe e instale o NetAssistant](/pt-BR/download), disponível para Windows, macOS e Linux
2. Siga o [tutorial de MQTT](/pt-BR/guide/mqtt) para criar uma conexão, assinar e publicar sua primeira mensagem
3. Se não conseguir conectar ou receber mensagens, consulte a [solução de problemas de MQTT](/pt-BR/mqtt-troubleshooting)
4. Para conexões criptografadas, escolha um modo de verificação do certificado na [configuração de TLS do MQTT](/pt-BR/mqtt-tls)

## Encontre uma página por tarefa

| O que você quer fazer | Vá para |
| ---- | ---- |
| Entender o que o cliente oferece | [Cliente MQTT](/pt-BR/mqtt-client) |
| Conectar a um broker, assinar e publicar pela primeira vez | [Tutorial de MQTT](/pt-BR/guide/mqtt) |
| Configurar TLS, certificados autoassinados e autenticação mútua | [MQTT TLS](/pt-BR/mqtt-tls) |
| Usar expiração de sessão, receive maximum e códigos de motivo | [MQTT 5.0](/pt-BR/mqtt-5) |
| Verificar QoS, retain, última vontade e curingas | [Cenários de teste de MQTT](/pt-BR/mqtt-testing) |
| Conexão recusada, falha na assinatura, nenhuma mensagem chegando | [Solução de problemas de MQTT](/pt-BR/mqtt-troubleshooting) |
| Instalar no Windows / macOS / Linux | [Windows](/pt-BR/download), [macOS](/pt-BR/download), [Linux](/pt-BR/download) |
| Comparar com MQTTX, Explorer e MQTT.fx | [Comparativo de clientes MQTT](/pt-BR/compare/) |
| Consultar rapidamente portas, ID do cliente, QoS e dúvidas parecidas | [FAQ de MQTT](/pt-BR/mqtt-faq) |

## Recursos em resumo

- Versões de protocolo: MQTT 3.1.1 e 5.0, alternáveis na mesma configuração de conexão
- Transporte: `mqtt://` (1883), `mqtts://` (8883), `ws://` (8083) e `wss://` (8084); o MQTT over WebSocket usa um caminho configurável (padrão `/mqtt`). O TLS aceita raízes do sistema, uma AC personalizada, verificação ignorada e TLS mútuo tanto para `mqtts://` quanto para `wss://`
- Envio e recebimento: QoS 0/1/2, retain, mensagens de última vontade, assinaturas com curingas e chaves individuais por assinatura
- 5.0: Clean Start, expiração de sessão, receive maximum e códigos de motivo de conexão, assinatura e publicação
- Depuração: busca de mensagens, árvore de tópicos da sessão que filtra por tópico exato ou prefixo, favoritos, exportação em TXT / JSON / CSV, resposta automática e envio periódico
- Limites: sem cliente independente para o protocolo WebSocket, sem scripts, sem assinaturas compartilhadas e sem teste de carga MQTT

Para ver todas as configurações, consulte o [cliente MQTT](/pt-BR/mqtt-client).

## Instalação por plataforma

| Plataforma | Método de instalação |
| ---- | ---- |
| Windows | winget, instalador ou zip portátil; veja a [versão para Windows](/pt-BR/download) |
| macOS | DMG universal ou zip; veja a [versão para macOS](/pt-BR/download) |
| Linux | deb, AppImage, tar.gz; veja a [versão para Linux](/pt-BR/download) |

## Escolha e comparação

- [Visão geral comparativa de clientes MQTT](/pt-BR/compare/): MQTTX vs MQTT Explorer vs MQTT.fx e NetAssistant, e onde cada um se encaixa
- [Comparativo com o MQTTX](/pt-BR/comparison-mqttx): as diferenças em scripts, 5.0 completo e visualização de dados
- [Comparativo com o MQTT Explorer](/pt-BR/compare/mqtt-explorer): árvore de tópicos da sessão ou árvore de todo o broker
- [Comparativo com o MQTT.fx](/pt-BR/compare/mqtt-fx): licença comercial ou gratuito e open source

## Ordem de leitura sugerida

- Iniciantes: tutorial → cliente → solução de problemas
- Plataforma/backend: 5.0 → cenários de teste → solução de problemas
- Campo/hardware: página de instalação no Windows ou Linux → tutorial → TLS
- Escolha de ferramenta: visão geral comparativa → comparativo do concorrente correspondente → cliente

## Páginas relacionadas

- [Cliente MQTT](/pt-BR/mqtt-client)
- [Tutorial de MQTT](/pt-BR/guide/mqtt)
- [FAQ de MQTT](/pt-BR/mqtt-faq)
- [Baixar o NetAssistant](/pt-BR/download)
