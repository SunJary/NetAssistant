---
title: Editor de Pipeline - Transforme frames em mensagens legíveis e gráficos
description: "Use o pipeline de exibição do NetAssistant: abra o editor, escreva passos, armazene chaves, visualize cada passo, alterne os modos de exibição e plote valores do pipeline como gráficos, com um livro de receitas executável."
---

# Editor de Pipeline

Um pipeline transforma um frame recebido em texto e números legíveis. Ele é **somente para exibição**:
os bytes na rede, a visão Hex e os dados brutos exportados nunca são modificados.

Os pipelines são configurados por conexão. Conexões sem pipeline mostram o frame bruto
exatamente como antes.

## Abrir o editor

Abra o menu de contexto da conexão e escolha o item de pipeline, ou use o botão de pipeline
na barra de ferramentas de mensagens. O editor é dividido em dois painéis: passos à esquerda, ferramentas à direita.

![Captura de tela do editor de pipeline](../../../assets/screenshots/en/screenshot_pipeline_editor.png)

## Escrever passos

Cada linha é um passo. Um passo sem argumento trabalha sobre o **valor principal** (`self`),
que começa como os bytes recebidos:

```
base64_decode
json_parse
get("/data/temp")
float(self)
```

- `let nome = expressão` registra um valor intermediário sem alterar o valor principal;
- `function(a, b)` passa argumentos posicionais;
- `function(key: ..., mode: ...)` passa argumentos nomeados;
- `valor |> function` envia um valor para uma função.

Pressione Ajuda no editor para abrir a consulta de sintaxe integrada, ou leia a
[referência da linguagem](/pt-BR/pipeline-language) completa.

## Gerenciar chaves

Segredos nunca devem ficar no texto do pipeline. Guarde-os na aba **Chaves** e referencie pelo
nome:

```
sm4_decrypt(key: hex_decode(secret.pk), mode: "cbc", iv_hex: "00000000000000000000000000000000", padding: "pkcs7")
```

- as chaves são salvas no keychain do sistema (Gerenciador de Credenciais do Windows / Keychain do macOS); quando não há
  keychain disponível, elas caem para um arquivo local e o editor mostra um aviso de
  conteúdo sem proteção;
- o armazenamento mantém o texto como digitado: uma chave hexadecimal precisa de `hex_decode`, uma passphrase é usada
  como bytes UTF-8;
- as prévias mostram `***`, e um pipeline não pode ter uma chave pura como saída.

## Visualizar antes de salvar

O painel de prévia executa o pipeline sobre a **mensagem selecionada** e mostra o valor e o tipo de cada passo,
de modo que uma decodificação errada fica visível antes de chegar à lista de mensagens.

Os erros de validação indicam o passo e a coluna que falharam:

- função desconhecida ou nome/quantidade de argumentos incorretos;
- variável não definida;
- chave não definida (cadastre-a na aba Chaves ou corrija o nome).

Salvar fica bloqueado enquanto houver um erro, então um pipeline quebrado não pode esconder mensagens.

## Modos de exibição e selos de falha

A lista de mensagens pode mostrar o **frame bruto** ou o **resultado do pipeline**. Quando um pipeline falha
em uma mensagem, essa mensagem mantém um selo de falha; passe o mouse para ver o passo que falhou e o motivo.
O frame bruto está sempre disponível, então um bug no pipeline nunca perde dados.

## Gráficos

Os eixos dos gráficos também são expressões de pipeline: defina `x` (tempo ou índice) e `y` (valor) na configuração
do gráfico, escolha o modo de exibição e abra a janela do gráfico para ver a série selecionada
como linha do tempo. Os valores vêm da mesma saída de pipeline mostrada na lista de mensagens.

![Captura de tela da janela do gráfico](../../../assets/screenshots/en/screenshot_chart_dialog.png)

Nenhuma das duas expressões precisa ser digitada à mão:

- **Campos** ao lado de cada eixo lista os campos JSON da última mensagem recebida, os offsets nos bytes originais
  e o valor principal, e insere a expressão certa na posição do cursor;
- **Modelos** preenchem as duas colunas nos casos comuns (valor único, campo JSON, binário de 16 bits, comprimento do frame);
- **Teste rápido** avalia a expressão do eixo Y com essa mensagem e mostra o valor, o instante e a origem, ou o motivo
  da falha, antes de salvar;
- clicar com o botão direito em uma bolha de mensagem oferece **Definir como eixo Y do gráfico** com a mesma lista de campos.

Os erros de validação nomeiam o eixo e a coluna (`Coluna 5 do eixo Y: …`) — as expressões de gráfico são uma única
expressão, então não há número de passo.

## Para onde ir agora

- [Livro de receitas do pipeline](/pt-BR/pipeline-cookbook): nove receitas executáveis, de Base64 a um envelope
  SM4 duplo, mais uma tabela de solução de problemas;
- [Referência da linguagem](/pt-BR/pipeline-language): todas as funções, regras de chaves e semântica dos gráficos.
