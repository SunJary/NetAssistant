---
title: "Depuração Modbus TCP - Frames e CRC16"
description: "Monte e envie frames Modbus TCP como hexadecimal estruturado, inspecione respostas brutas, exporte logs e calcule CRC16-Modbus na caixa de ferramentas. Sem parser Modbus nativo."
head:
  - - script
    - type: application/ld+json
    - |
      {
        "@context": "https://schema.org",
        "@graph": [
          {
            "@type": "SoftwareApplication",
            "name": "NetAssistant",
            "applicationCategory": "DeveloperApplication",
            "operatingSystem": "Windows 10+, macOS 10.15+, Linux",
            "description": "Uma ferramenta de depuração de rede para montar e enviar frames Modbus TCP como hexadecimal, com CRC16-Modbus na caixa de ferramentas e respostas automáticas.",
            "url": "https://netassistant.trydo.top/pt-BR/modbus-tcp",
            "downloadUrl": "https://github.com/SunJary/NetAssistant/releases",
            "license": "https://www.apache.org/licenses/LICENSE-2.0",
            "offers": { "@type": "Offer", "price": "0", "priceCurrency": "USD" }
          },
          {
            "@type": "FAQPage",
            "mainEntity": [
              {
                "@type": "Question",
                "name": "O NetAssistant é um cliente do protocolo Modbus?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Não. Ele fornece conectividade TCP e envio/recebimento hexadecimal; você mesmo monta os códigos de função e os dados."
                }
              },
              {
                "@type": "Question",
                "name": "O Modbus TCP precisa de CRC?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Não. O MBAP inclui um campo de comprimento e o TCP garante a integridade; o CRC16-Modbus é para frames RTU."
                }
              },
              {
                "@type": "Question",
                "name": "Como monto uma requisição?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Concatene ID de transação + 0000 + comprimento + ID de unidade + código de função + dados e envie no modo hexadecimal."
                }
              },
              {
                "@type": "Question",
                "name": "É possível simular um escravo Modbus?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "No nível de bytes: escute na porta 502 com um servidor TCP e retorne hexadecimal fixo por meio das regras de resposta. Modelos de registradores e códigos de exceção exigem um dispositivo real ou um simulador dedicado."
                }
              },
              {
                "@type": "Question",
                "name": "Por que o dispositivo não responde?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Verifique se a porta é 502, se o ID de unidade está correto, se o campo de comprimento corresponde à contagem real de bytes e se o dispositivo espera framing RTU over TCP."
                }
              }
            ]
          }
        ]
      }
---

# Depuração Modbus TCP: falando em frames hexadecimais

Primeiro, o limite: **o NetAssistant não é um cliente do protocolo Modbus**. Ele não entende códigos de função, endereços de registrador ou modelos de dados, e não traz tabela de pontos. Ele fornece uma conexão TCP e envio/recebimento hexadecimal — você monta os bytes conforme a especificação Modbus, e a ferramenta os envia literalmente e mostra a resposta. Para trabalho de integração em que cada byte importa, isso muitas vezes é mais direto.

> [Baixar o NetAssistant](/pt-BR/download) · [Ferramenta de depuração TCP](/pt-BR/tcp-debug-tool) · [Todos os recursos](/pt-BR/features)

![Envio e recebimento hexadecimal](../../assets/screenshots/en/screenshot_hex.png)

## Para quem é

- **Integração de PLC e gateways**: verificar se a porta 502 responde e se os frames estão estruturados corretamente
- **Desenvolvimento de protocolo**: comparar requisições e respostas byte a byte, incluindo o comprimento MBAP e o ID de unidade
- **Reprodução de falhas**: reenviar um único frame para decidir se o problema é o frame ou a aplicação
- **Verificações rápidas**: evitar instalar um mestre Modbus completo para uma sessão de depuração

## Layout do frame Modbus TCP

Um frame Modbus TCP é um cabeçalho MBAP seguido de um PDU:

| Campo | Comprimento | Significado |
| ---- | ---- | ---- |
| ID de transação | 2 bytes | Emparelha requisição e resposta; um contador funciona bem |
| ID de protocolo | 2 bytes | Sempre `00 00` para Modbus |
| Comprimento | 2 bytes | Número de bytes seguintes (ID de unidade + PDU) |
| ID de unidade | 1 byte | Endereço do escravo, muitas vezes usado atrás de gateways |
| Código de função | 1 byte | Por exemplo, 03 ler registradores de holding, 06 escrever registro único |
| Dados | N bytes | Endereço inicial, quantidade ou valor |

Observação: **o Modbus TCP não tem CRC**. A integridade vem do TCP e do campo de comprimento do MBAP. `CRC16-Modbus` é um checksum do Modbus RTU e pertence ao fim de um frame RTU apenas.

## Exemplo: ler registradores de holding

Ler 10 registradores de holding a partir do endereço 0 da unidade 1:

```text
00 01 00 00 00 06 01 03 00 00 00 0A
```

- `00 01`: ID de transação
- `00 00`: ID de protocolo
- `00 06`: comprimento = ID de unidade (1) + código de função (1) + dados (4)
- `01`: ID de unidade
- `03`: ler registradores de holding
- `00 00`: endereço inicial
- `00 0A`: quantidade, 10 registradores

Uma resposta normal pode ser:

```text
00 01 00 00 00 05 01 03 02 00 64
```

`00 64` é 100 em decimal. Se o código de função virar `83`, o escravo retornou uma exceção; consulte o manual do dispositivo para endereço ilegal, quantidade ilegal ou problemas de permissão.

## Como fazer no NetAssistant

1. Crie um cliente TCP e conecte-se ao dispositivo na porta 502
2. Mude a área de envio para o modo hexadecimal e cole o frame completo
3. Envie e inspecione a resposta; mantenha a exibição hexadecimal ativa para comparação byte a byte
4. Para polling, habilite o envio periódico e defina o intervalo como o período de amostragem
5. Para simular um escravo, crie um servidor TCP na porta 502 e use regras de resposta para retornar uma resposta hexadecimal fixa quando os bytes da requisição corresponderem

![Conversão de texto e hexadecimal](../../assets/screenshots/en/screenshot_text_hex_convert.png)

## Onde o CRC16-Modbus se encaixa

Frames Modbus RTU sobre serial terminam com um CRC de 2 bytes, primeiro o byte baixo. O grupo Checksum da caixa de ferramentas oferece `CRC16-Modbus`: cole os bytes hexadecimais sem o CRC para obter o valor. Como o NetAssistant não tem suporte a serial, isso é útil principalmente para:

- Verificar um frame RTU capturado em um trace ou documentado em um manual
- Preparar bytes RTU para um gateway ou conversor de protocolo

Frames Modbus TCP não precisam nem carregam esse checksum.

## FAQ

### O NetAssistant é um cliente do protocolo Modbus?

Não. Ele fornece conectividade TCP e envio/recebimento hexadecimal; você mesmo monta os códigos de função e os dados.

### O Modbus TCP precisa de CRC?

Não. O MBAP inclui um campo de comprimento e o TCP garante a integridade; o CRC16-Modbus é para frames RTU.

### Como monto uma requisição?

Concatene ID de transação + 0000 + comprimento + ID de unidade + código de função + dados e envie no modo hexadecimal.

### É possível simular um escravo Modbus?

No nível de bytes: escute na porta 502 com um servidor TCP e retorne hexadecimal fixo por meio das regras de resposta. Modelos de registradores e códigos de exceção exigem um dispositivo real ou um simulador dedicado.

### Por que o dispositivo não responde?

Verifique se a porta é 502, se o ID de unidade está correto, se o campo de comprimento corresponde à contagem real de bytes e se o dispositivo espera framing RTU over TCP.

## Páginas relacionadas

- [Envio em hexadecimal](/pt-BR/hex-send)
- [Ferramenta de depuração TCP](/pt-BR/tcp-debug-tool)
- [Sticky packets TCP](/pt-BR/tcp-sticky-packet)
- [Ferramenta de depuração de rede para Windows](/pt-BR/windows-network-debug-tool)
- [Todos os recursos](/pt-BR/features)
- [Baixar o NetAssistant](/pt-BR/download)
