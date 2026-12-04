---
title: Tutorial de MQTT - Conecte a um broker, assine e publique
description: "Tutorial passo a passo do cliente MQTT: crie uma conexão, conecte a um broker, assine tópicos, publique mensagens e configure TLS, com um exemplo local de Mosquitto e links de solução de problemas. MQTT 3.1.1 / 5.0."
head:
  - - script
    - type: application/ld+json
    - |
      {
        "@context": "https://schema.org",
        "@type": "FAQPage",
        "mainEntity": [
          {
            "@type": "Question",
            "name": "Qual é a porta padrão do MQTT?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "O MQTT simples usa a porta 1883 por padrão, o TLS usa 8883 e o MQTT over WebSocket costuma usar 8083 (ws) ou 8084 (wss). Escolha mqtts:// (8883) ou wss:// (8084) para TLS, caso contrário o handshake falha; ws/wss também aceitam um caminho configurável (padrão /mqtt)."
            }
          },
          {
            "@type": "Question",
            "name": "Posso usar qualquer ID do cliente?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "O ID deve ser exclusivo por broker. Reutilizar um ID derruba a conexão anterior; duplicar uma conexão no NetAssistant gera um novo ID do cliente automaticamente."
            }
          },
          {
            "@type": "Question",
            "name": "Por que não recebo mensagens após assinar?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Verifique se a chave da assinatura está ligada e se o tópico de publicação corresponde ao filtro; depois confira retain, QoS, ACL e configurações de sessão. Veja a solução de problemas de MQTT para o fluxo completo."
            }
          },
          {
            "@type": "Question",
            "name": "O NetAssistant oferece suporte a MQTT over WebSocket?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Sim. Escolha o transporte ws:// (8083) ou wss:// (8084) e defina o Caminho WebSocket (padrão /mqtt), por exemplo ws://broker.emqx.io:8083/mqtt. TLS e certificados de cliente funcionam da mesma forma que com mqtts://."
            }
          },
          {
            "@type": "Question",
            "name": "Devo escolher MQTT 5.0?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "A maioria dos brokers funciona com 3.1.1. Escolha o 5.0 para expiração de sessão, receive maximum ou códigos de motivo mais específicos; propriedades do usuário, Will Delay e assinaturas compartilhadas não são oferecidos."
            }
          }
        ]
      }
---

# Tutorial de MQTT: da conexão à sua primeira mensagem

A forma mais rápida de verificar se um dispositivo está publicando ou se um comando da plataforma está sendo entregue é conectar um cliente MQTT ao broker, assinar o tópico e observar o tráfego. Este tutorial percorre todo o fluxo com o NetAssistant: criar uma conexão, conectar, assinar, publicar e verificar, seguido de TLS e de testes com um broker local.

> Já conectou mas não recebe nada? Vá para [Solução de problemas de MQTT](/pt-BR/mqtt-troubleshooting).

## Antes de começar

1. Instale o NetAssistant: no Windows, execute `winget install SunJary.NetAssistant`, ou use a [página de download](/pt-BR/download) para outras plataformas.
2. Tenha um broker pronto: Mosquitto local, EMQX ou uma plataforma IoT na nuvem, com endereço, porta e credenciais.
3. Saiba qual tópico deseja assinar ou no qual publicar; consulte a documentação do dispositivo ou da plataforma em vez de adivinhar.

## Passo 1: crie uma conexão MQTT

Clique em `+ Novo` à esquerda, escolha **MQTT** como protocolo e preencha:

| Campo | Descrição |
| ----- | ----- |
| Transporte | `mqtt://` (1883), `mqtts://` (8883), `ws://` (8083) ou `wss://` (8084); ws/wss mostram um campo Caminho WebSocket (padrão `/mqtt`) |
| Host / porta | Nome do host e porta do broker; 1883 para mqtt, 8883 para mqtts, 8083 para ws e 8084 para wss |
| ID do cliente | Deve ser exclusivo por broker; quando vazio, o 5.0 força um clean start |
| Usuário / senha | Obrigatórios quando o broker habilita autenticação; deixe vazio para acesso anônimo |
| Keep-alive | Intervalo de heartbeat, 60 segundos por padrão; aumente em redes instáveis |
| Versão do protocolo | 5.0 (padrão) ou 3.1.1, conforme o suporte do broker |

Os ajustes adicionais reúnem a sessão limpa e as mensagens de última vontade (tópico / payload / QoS / retain). O nome da conexão é opcional; quando definido, a lista e o título da aba o exibem, o que ajuda a separar ambientes.

![Nova conexão MQTT](../../../assets/screenshots/en/screenshot_mqtt_new_client.png)

## Passo 2: conecte ao broker

Clique em `Conectar`. Em caso de sucesso, a página de detalhes mostra o broker, a versão do protocolo e o estado da conexão; em caso de falha, um motivo legível aparece no canto superior direito:

- 3.1.1 retorna um código de erro CONNACK (versão de protocolo não suportada, identificador rejeitado, falha de autenticação etc.)
- 5.0 mostra um código de motivo específico, como `0x86` para usuário ou senha inválidos e `0x87` para não autorizado
- Problemas de TLS, como certificado expirado, nome de host incompatível ou cadeia não confiável, são informados separadamente

Se a conexão nunca se estabelecer, comece pelas [verificações rápidas](/pt-BR/mqtt-troubleshooting).

![Interface do cliente MQTT](../../../assets/screenshots/en/screenshot_mqtt_client.png)

## Passo 3: assine um tópico

No bloco **Assinaturas** à esquerda, clique em `＋` e informe um tópico e QoS. Formas comuns de curinga:

- `device/+/status`: `+` corresponde a um único nível, então combina com `device/1/status`, mas não com `device/1/2/status`
- `device/#`: `#` corresponde a vários níveis e deve ser o último segmento
- `$SYS/#`: tópicos de sistema que começam com `$` precisam ser assinados explicitamente; `#` não os abrange

Cada assinatura tem sua própria chave: ela só acende depois que o broker confirma (SUBACK), e uma falha ou timeout de 10 segundos a desliga com um motivo. Para um primeiro teste, assine `test/#` e depois reduza para os tópicos reais.

## Passo 4: publique uma mensagem

Na área de envio, informe um tópico, escolha QoS e retain, digite o payload e publique:

- **QoS 0**: no máximo uma vez, mais rápido, mensagens podem ser perdidas
- **QoS 1**: pelo menos uma vez, pode duplicar, a escolha usual para telemetria de dispositivos
- **QoS 2**: exatamente uma vez, maior sobrecarga, para comandos que não podem repetir
- **retain**: o broker mantém a última mensagem e a entrega imediatamente a novos assinantes

Assine antes de publicar para que a mensagem apareça na sua própria visualização. O menu suspenso à direita do campo de tópico lembra os tópicos recentes junto com QoS e retain.

## Passo 5: verifique e salve

A visualização de mensagens rotula cada entrada com seu tópico e marca mensagens retidas; clique duas vezes em uma etiqueta de tópico para copiar o tópico bruto. Alterne a barra lateral para **Tópicos** para ver os tópicos desta sessão e clique em uma folha para filtrar o fluxo por aquele tópico exato, ou em um ramo para filtrar por prefixo; **Todos os tópicos** limpa o filtro. Os resultados da busca também são destacados dentro de cada balão. As configurações de conexão são salvas automaticamente e ficam prontas na próxima inicialização.

Quando a publicação falha, a notificação no canto superior direito informa o tópico de destino e o motivo (o MQTT 5 distingue casos como não autorizado); notificações idênticas aparecem uma vez a cada 3 segundos, enquanto o log continua registrando cada entrada.

## Conecte via TLS (opcional)

Se o broker exige criptografia, escolha `mqtts://` (8883) ou `wss://` (8084) e defina como verificar o certificado:

- **Raízes do sistema**: o broker usa um certificado de uma AC pública
- **AC personalizada**: AC própria ou cadeia privada, como arquivo PEM
- **Ignorar verificação**: apenas para certificados de desenvolvimento autoassinados; o tráfego continua criptografado, mas a identidade não é verificada

Para TLS mútuo, informe também um certificado de cliente e uma chave privada (PEM, em par). Veja [Configuração de TLS do MQTT](/pt-BR/mqtt-tls) e [MQTT over TLS](/pt-BR/mqtt-client) para os detalhes.

## Execute um broker local

Se você ainda não tem um broker, o Mosquitto basta para verificar o fluxo. Crie `mosquitto.conf`:

```ini
listener 1883
allow_anonymous true
```

Inicie:

```bash
mosquitto -c mosquitto.conf -v
```

Depois conecte a `127.0.0.1:1883` no NetAssistant, assine `test/#` e publique em `test/hello`. Essa configuração é apenas para testes locais; em produção, habilite autenticação e TLS.

## FAQ

### Qual é a porta padrão do MQTT?

O MQTT simples usa a porta 1883 por padrão, o TLS usa 8883 e o MQTT over WebSocket costuma usar 8083 (ws) ou 8084 (wss). Escolha mqtts:// (8883) ou wss:// (8084) para TLS, caso contrário o handshake falha; ws/wss também aceitam um caminho configurável (padrão /mqtt).

### Posso usar qualquer ID do cliente?

O ID deve ser exclusivo por broker. Reutilizar um ID derruba a conexão anterior; duplicar uma conexão no NetAssistant gera um novo ID do cliente automaticamente.

### Por que não recebo mensagens após assinar?

Verifique se a chave da assinatura está ligada e se o tópico de publicação corresponde ao filtro; depois confira retain, QoS, ACL e configurações de sessão. Veja a [solução de problemas de MQTT](/pt-BR/mqtt-troubleshooting) para o fluxo completo.

### O NetAssistant oferece suporte a MQTT over WebSocket?

Sim. Escolha o transporte ws:// (8083) ou wss:// (8084) e defina o Caminho WebSocket (padrão /mqtt), por exemplo ws://broker.emqx.io:8083/mqtt. TLS e certificados de cliente funcionam da mesma forma que com mqtts://.

### Devo escolher MQTT 5.0?

A maioria dos brokers funciona com 3.1.1. Escolha o 5.0 para expiração de sessão, receive maximum ou códigos de motivo mais específicos; propriedades do usuário, Will Delay e assinaturas compartilhadas não são oferecidos.

## Próximos passos

- Problemas de conexão ou assinatura: [Solução de problemas de MQTT](/pt-BR/mqtt-troubleshooting)
- Recursos e configurações completos: [Cliente MQTT](/pt-BR/mqtt-client)
- Como difere do MQTTX: [Comparativo da alternativa MQTTX](/pt-BR/comparison-mqttx)
- [Baixar o NetAssistant](/pt-BR/download)
