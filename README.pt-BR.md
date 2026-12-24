<img src="assets/penumbra.png" width="96" alt="">

# Penumbra

Filtro escuro transparente para Windows 10 e 11. Ele escurece a tela além do
que o brilho do Windows e do monitor permite, e você continua clicando em tudo
normalmente.

[English](README.md)

![Painel do Penumbra com um monitor e duas áreas](assets/painel.png)

- Escurece monitores inteiros ou só um pedaço da tela, cada um com seu nível.
- Fica na bandeja e pode iniciar com o Windows.
- É um `.exe` de menos de 1 MB, sem instalação e sem acesso à internet.

O app aparece em português quando o Windows está em português, e em inglês nos
demais idiomas.

Quer escurecer só as páginas do navegador? Veja o
[Penumbra Lite](extension/README.pt-BR.md), para Chrome e Firefox.

## Baixar

Baixe o `.zip` na [página da versão mais recente](https://github.com/MatheusLobo/penumbra/releases/latest)
e extraia em uma pasta fixa.

O executável ainda não é assinado, então o Windows pode mostrar um aviso do
SmartScreen na primeira vez. O `.zip` é compilado pelo GitHub Actions a partir
deste código.

## Como usar

1. Abra o `penumbra.exe`.
2. Escolha o que escurecer:
   - **Um monitor inteiro:** ligue a chave do monitor.
   - **Só um pedaço da tela:** clique em **Nova área** e arraste o mouse.
3. Use o slider de cada cartão para escurecer de 0% a 95%.
4. Para mover uma área ou mudar o tamanho, clique em **Ajustar**, arraste a área
   ou as bordas e aperte Enter.
5. Aperte **Ctrl + Alt + P** para pausar ou retomar todos os filtros.

Fechar a janela só esconde o painel: o Penumbra continua na bandeja, ao lado do
relógio. Clique no ícone da lua para abrir o painel, ou com o botão direito para
ligar filtros, pausar ou sair.

Para o Penumbra abrir sozinho, ligue **Iniciar com o Windows** no painel. Ele
começa na bandeja com os filtros pausados: aperte **Ctrl + Alt + P** para ligar
todos como estavam. Se o `penumbra.exe` mudar de pasta, é preciso ligar a opção de
novo.

Ao sair e abrir o programa de novo, tudo volta como estava. As escolhas ficam em `%APPDATA%\Penumbra\settings.json`.

Onde uma área passa por cima de um monitor escurecido, vale o nível da área. Uma
área em 0% deixa aquele pedaço claro e o resto escuro.

O limite de 95% é proposital: a tela nunca fica totalmente preta.

## Limitações conhecidas

- O filtro escurece a imagem, mas não reduz a luz de fundo do monitor.
- O cursor do mouse continua com o brilho normal.
- O Menu Iniciar e a Central de Notificações do Windows 11 podem aparecer por
  cima do filtro.
- A tela do UAC, a de bloqueio e jogos em tela cheia exclusiva não são escurecidos.
- Capturas de tela podem sair escurecidas.

## Próximos passos

- [ ] Atalhos personalizáveis para ligar, clarear e escurecer
- [ ] Controle global, para todos os filtros de uma vez

## Desenvolvimento

É preciso ter o [Rust](https://rustup.rs) instalado.

```
cargo test
cargo run
cargo build --release
```

| Arquivo | Conteúdo |
|---|---|
| `src/level.rs` | Regras do nível de escurecimento |
| `src/geometry.rs` | Cálculos com retângulos |
| `src/settings.rs` | As escolhas salvas em JSON |
| `src/texts.rs` | Os textos da interface em cada idioma |
| `src/native/panel.rs` | O painel de controle |
| `src/native/tray.rs` | O ícone na bandeja e o menu dele |
| `src/native/autostart.rs` | O início junto com o Windows |
| `src/native/theme.rs` | Cores e desenho dos controles |
| `src/native/overlay.rs` | A janela do filtro e o ajuste com o mouse |
| `src/native/selector.rs` | A tela para desenhar uma área |
| `src/native/monitors.rs` | A lista de monitores |

`level.rs`, `geometry.rs` e `settings.rs` não dependem do Windows, então
`cargo test` funciona em qualquer sistema.

Encontrou um problema ou tem uma ideia? Abra uma
[issue](https://github.com/MatheusLobo/penumbra/issues). Para problemas, conte a
versão do Windows e quantos monitores você usa.

As mudanças de cada versão estão no [CHANGELOG](CHANGELOG.md).

## Licença

[MIT](LICENSE)
