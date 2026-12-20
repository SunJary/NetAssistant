---
title: "Configuração de MQTT TLS: verificação, certificados autoassinados e mTLS"
description: "Configurações de MQTT TLS do NetAssistant: raízes do sistema, AC personalizada ou verificação ignorada, certificados autoassinados, TLS mútuo e ALPN, além de correções para erros de handshake TLS."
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
            "name": "Qual porta o MQTT TLS usa?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "O TLS normalmente usa 8883 (mqtts) e 8084 (wss), enquanto o MQTT simples usa 1883 (mqtt) e 8083 (ws). O tipo de conexão e a porta devem corresponder, caso contrário a conexão falha durante o handshake."
            }
          },
          {
            "@type": "Question",
            "name": "Certificados autoassinados sempre exigem ignorar a verificação?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Não. Colocar o PEM da AC privada em AC personalizada é mais seguro; ignore a verificação apenas para depuração temporária quando não houver arquivo de AC disponível."
            }
          },
          {
            "@type": "Question",
            "name": "Ignorar a verificação do certificado é seguro?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "O tráfego continua criptografado, mas a identidade do broker não é verificada, então existe risco de ataque man-in-the-middle. Serve apenas para ambientes locais ou de teste."
            }
          },
          {
            "@type": "Question",
            "name": "O NetAssistant oferece suporte a TLS mútuo?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Sim. Informe um certificado de cliente e uma chave privada em par (PEM); o lado do broker precisa habilitar a configuração correspondente."
            }
          },
          {
            "@type": "Question",
            "name": "O conteúdo do certificado é salvo na configuração?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Não. A configuração armazena apenas caminhos de arquivo, não o conteúdo PEM, e a chave privada nunca é gravada no arquivo de configuração."
            }
          }
        ]
      }
---

# MQTT TLS: verificação de certificado, certificados autoassinados e TLS mútuo

Redes públicas, plataformas IoT na nuvem e a maioria dos brokers de produção exigem conexões criptografadas. O cliente MQTT do NetAssistant usa as mesmas configurações de TLS no 3.1.1 e no 5.0: defina a porta, escolha um modo de verificação e adicione um certificado de cliente quando necessário. Certificados expirados, nomes de host incompatíveis e cadeias não confiáveis aparecem como erros de handshake legíveis.

![Configurações de MQTT TLS: modos de verificação de certificado e certificado de cliente](../../assets/screenshots/en/screenshot_mqtt_advanced.png)

## Quando você precisa de TLS

- O broker escuta em 8883 (`mqtts`) ou 8084 (`wss`), ou a plataforma na nuvem exige TLS explicitamente
- O tráfego cruza a internet pública, uma rede corporativa externa ou Wi-Fi não confiável
- A plataforma exige TLS mútuo, então o cliente precisa apresentar um certificado
- A depuração local pode usar texto simples na 1883; quando funcionar, mude o tipo de conexão para `mqtts://` ou `wss://` e teste novamente antes de ir para produção

> O MQTT over WebSocket também é suportado: `wss://` usa os mesmos três modos de verificação e o mesmo TLS mútuo que `mqtts://`, e o Caminho WebSocket padrão é `/mqtt`. Um cliente independente para o protocolo WebSocket continua não sendo oferecido.

## Três modos de verificação do certificado

| Modo | Quando usar | Comportamento |
| ---- | ---- | ---- |
| Raízes do sistema (padrão) | O certificado do broker é emitido por uma AC pública | Verificado com a cadeia de confiança do sistema operacional |
| AC personalizada | AC privada, cadeia de certificados privada, AC interna corporativa | Lê o arquivo PEM indicado para verificar a cadeia |
| Verificação ignorada | Depuração temporária, certificado autoassinado sem arquivo de AC | Sem checagem de identidade; o tráfego continua criptografado |

A AC personalizada é mais segura que ignorar a verificação: mantém a criptografia e ainda confirma que você chegou ao broker certo. Depois de selecioná-la, clique em "Escolher arquivo" para preencher o caminho do PEM.

## Passos de configuração

1. Defina a porta como a porta TLS do broker, normalmente `8883` para `mqtts` ou `8084` para `wss`.
2. Mude o **Transporte** para **mqtts://** ou **wss://**.
3. Escolha um modo de verificação para a origem do certificado; para uma AC privada, aponte para o arquivo PEM dela.
4. Se o broker exige TLS mútuo, informe o certificado de cliente e a chave privada (PEM, em par).
5. Se o broker exige ALPN, informe os nomes de protocolo separados por vírgulas, por exemplo `mqtt`; deixe vazio para omiti-los.
6. Clique em conectar; se o handshake falhar, verifique a porta, a cadeia de certificados e o nome de host conforme indicado.

Os caminhos de certificado são salvos com a configuração de conexão, mas o conteúdo PEM e a chave privada não são gravados nela.

## Testando com um certificado autoassinado

Para verificar o TLS localmente, gere um certificado com um SAN para evitar incompatibilidade de nome de host:

```bash
openssl req -x509 -newkey rsa:2048 -nodes -days 365 \
  -keyout server.key -out server.crt \
  -subj "/CN=broker.local" \
  -addext "subjectAltName=DNS:broker.local,IP:127.0.0.1"
```

Uma configuração TLS mínima para o Mosquitto:

```ini
listener 8883
cafile ca.crt
certfile server.crt
keyfile server.key
```

Conecte o cliente a `broker.local:8883` (ou `127.0.0.1:8883`), escolha AC personalizada e aponte para o arquivo da AC. Se você usa um único certificado autoassinado, também pode apontar diretamente para `server.crt` como arquivo da AC. Use "Verificação ignorada" apenas quando não for possível obter um arquivo de certificado.

## TLS mútuo (mTLS)

Depois que o broker habilita `require_certificate true`, o cliente precisa apresentar um certificado assinado por uma AC confiável:

1. Prepare o certificado de cliente, a chave privada e a AC que os emitiu.
2. Nas configurações de conexão, informe os caminhos do certificado de cliente e da chave privada; os dois devem ser fornecidos em par.
3. Chaves privadas nos formatos PKCS#8, PKCS#1 e SEC1 são suportadas; chaves criptografadas devem ser descriptografadas antes ou fornecidas em uma versão sem criptografia.
4. Escolha o modo de verificação da AC conforme a origem do certificado do broker; os certificados de cliente e de broker podem vir da mesma AC.

## ALPN

Alguns brokers ou gateways exigem negociação ALPN de TLS. Informe os nomes de protocolo no campo ALPN, separados por vírgulas; em caso de dúvida, deixe vazio para que o cliente não envie ALPN e a negociação não possa falhar.

## Erros comuns de handshake

| Mensagem | Causa | Correção |
| ---- | ---- | ---- |
| certificate verify failed / unknown CA | A cadeia de certificados não é confiável | Mude para AC personalizada e aponte para o arquivo de AC correto |
| hostname mismatch | O endereço de conexão não está no SAN do certificado | Conecte usando o domínio do certificado ou reemita o certificado |
| certificate expired | O certificado expirou | Renove-o; ignore a verificação temporariamente durante a depuração |
| Broker requires a client certificate | O TLS mútuo está habilitado | Adicione o certificado de cliente e a chave privada |
| handshake failure | Tipo de conexão e porta não correspondem, Caminho WebSocket errado ou ALPN diferente | Use mqtts:// (8883) ou wss:// (8084) para TLS, e mqtt:// (1883) ou ws:// (8083) para texto simples; ajuste o Caminho WebSocket; defina o ALPN conforme o broker exige |

Para mais problemas de conexão e assinatura, consulte [Solução de problemas de MQTT](/pt-BR/mqtt-troubleshooting).

## Recomendações de segurança

- Não use "Verificação ignorada" em produção
- Armazene chaves privadas separadamente, com permissões de arquivo restritas, e nunca as envie para um repositório
- Renove os certificados antes do vencimento; o cliente só precisa dos caminhos atualizados
- Prefira certificados com SAN em vez de depender do Common Name
- Com TLS mútuo, emita um certificado de cliente separado para cada dispositivo ou desenvolvedor

## FAQ

### Qual porta o MQTT TLS usa?

O TLS normalmente usa 8883 (mqtts) e 8084 (wss), enquanto o MQTT simples usa 1883 (mqtt) e 8083 (ws). O tipo de conexão e a porta devem corresponder, caso contrário a conexão falha durante o handshake.

### Certificados autoassinados sempre exigem ignorar a verificação?

Não. Colocar o PEM da AC privada em AC personalizada é mais seguro; ignore a verificação apenas para depuração temporária quando não houver arquivo de AC disponível.

### Ignorar a verificação do certificado é seguro?

O tráfego continua criptografado, mas a identidade do broker não é verificada, então existe risco de ataque man-in-the-middle. Serve apenas para ambientes locais ou de teste.

### O NetAssistant oferece suporte a TLS mútuo?

Sim. Informe um certificado de cliente e uma chave privada em par (PEM); o lado do broker precisa habilitar a configuração correspondente.

### O conteúdo do certificado é salvo na configuração?

Não. A configuração armazena apenas caminhos de arquivo, não o conteúdo PEM, e a chave privada nunca é gravada no arquivo de configuração.

## Páginas relacionadas

- Configurações de TLS e referência da interface: [Cliente MQTT](/pt-BR/mqtt-client)
- Solução de problemas de handshake: [Solução de problemas de MQTT](/pt-BR/mqtt-troubleshooting)
- Da conexão à primeira mensagem: [Tutorial de MQTT](/pt-BR/guide/mqtt)
- [Baixar o NetAssistant](/pt-BR/download)
