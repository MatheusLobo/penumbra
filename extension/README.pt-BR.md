# Penumbra Lite

A versão do [Penumbra](../README.pt-BR.md) para o Chrome e o Firefox. Ela escurece as
páginas da web, e você continua clicando em tudo normalmente.

[English](README.md)

<img src="../assets/lite.pt-BR.png" width="340" alt="Painel do Penumbra Lite com a página inteira e uma área">

- Escurece a página inteira ou só um pedaço dela, cada um com seu nível.
- Vale para todas as abas. Com **Multiabas**, cada aba guarda o próprio filtro.
- Não acessa a internet nem guarda os sites que você visita.

## Instalar

A extensão ainda não está nas lojas. Para testar, monte as pastas com o
[Node.js](https://nodejs.org) 22 ou mais novo:

```
cd extension
npm run build
```

**Chrome, Edge, Brave e outros baseados no Chromium** (versão 120 ou mais nova)

1. Abra `chrome://extensions` e ligue o **Modo do desenvolvedor**.
2. Clique em **Carregar sem compactação** e escolha a pasta `dist/chrome`.

Não apague a pasta depois, porque o navegador usa os arquivos dela.

**Firefox** (versão 142 ou mais nova)

1. Abra `about:debugging#/runtime/this-firefox`.
2. Clique em **Carregar extensão temporária** e escolha o `manifest.json` da
   pasta `dist/firefox`.

O Firefox remove a extensão ao fechar, porque só mantém as que a Mozilla assinou.

## Como usar

1. Clique no ícone da lua. Se ele não aparecer, procure no menu de extensões.
2. Ligue **Página inteira**, ou clique em **Nova área** e arraste o mouse.
3. Escolha o nível, de 0% a 95%.
4. Para mover uma área ou mudar o tamanho, clique em **Ajustar**. Enter confirma
   e Esc desfaz. As setas do teclado também movem a área.
5. Aperte **Alt + P** para pausar ou retomar tudo. O navegador permite
   trocar esse atalho na página de extensões.

Onde uma área passa por cima da página escurecida, vale o nível da área. Uma área
em 0% deixa aquele pedaço claro e o resto escuro.

### Multiabas

Desligada, o filtro é o mesmo em todas as abas e continua lá quando você abre o
navegador de novo.

Ligada, cada aba começa com o filtro comum e passa a ter o seu quando você muda
alguma coisa nela. Ele continua ao recarregar e ao mudar de site, e é esquecido
quando a aba ou o navegador fecha.

## Limitações conhecidas

- As barras do navegador, as páginas internas dele e a loja de extensões não são
  escurecidas. Para isso, use o [app para Windows](../README.pt-BR.md).
- A barra de rolagem e o cursor do mouse continuam com o brilho normal.
- A área fica presa à janela, e não ao texto: ela não acompanha a rolagem.

## Permissões

O navegador avisa que a extensão pode ler e alterar dados em todos os sites. Isso
é necessário para desenhar o filtro em qualquer página. O código não lê o conteúdo
das páginas e não envia nada. O que você escolhe fica só no seu navegador.

## Desenvolvimento

```
npm install
npm test
npm run lint
npm run package
```

`npm run package` cria os `.zip` para as lojas em `dist`.

| Arquivo | Conteúdo |
|---|---|
| `src/core.js` | Regras do nível e cálculos com retângulos |
| `src/store.js` | As escolhas salvas |
| `src/background.js` | Decide em quais abas o filtro entra |
| `src/page.js` | O filtro desenhado na página |
| `src/editor.js` | Desenhar e ajustar uma área com o mouse |
| `src/popup.*` | O painel |
| `build.mjs` | Monta a versão de cada navegador |
