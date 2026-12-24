<img src="assets/penumbra.png" width="96" alt="">

# Penumbra

Filtro escuro transparente para Windows 10 e 11. Ele escurece a tela além do
que o brilho do Windows e do monitor permite, e você continua clicando em tudo
normalmente.

*English: a lightweight, click-through dark overlay that dims your screen below
the minimum brightness of Windows and your monitor. Written in Rust.*

## Como usar

1. Abra o `penumbra.exe`. Não precisa instalar nada.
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

Para o Penumbra abrir sozinho, ligue **Iniciar com o Windows** no painel. Antes,
deixe o `penumbra.exe` em uma pasta fixa: se ele mudar de lugar, é preciso ligar
a opção de novo.

Ao sair e abrir de novo, tudo volta como estava. As escolhas ficam em `%APPDATA%\Penumbra\settings.json`.

Onde uma área passa por cima de um monitor escurecido, vale o nível da área. Uma
área em 0% deixa aquele pedaço claro e o resto escuro.

O limite de 95% é proposital: a tela nunca fica totalmente preta.

O executável ainda não é assinado, então o Windows pode mostrar um aviso do
SmartScreen na primeira vez.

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
| `src/native/panel.rs` | O painel de controle |
| `src/native/tray.rs` | O ícone na bandeja e o menu dele |
| `src/native/autostart.rs` | O início junto com o Windows |
| `src/native/theme.rs` | Cores e desenho dos controles |
| `src/native/overlay.rs` | A janela do filtro e o ajuste com o mouse |
| `src/native/selector.rs` | A tela para desenhar uma área |
| `src/native/monitors.rs` | A lista de monitores |

`level.rs`, `geometry.rs` e `settings.rs` não dependem do Windows, então
`cargo test` funciona em qualquer sistema.

## Licença

[MIT](LICENSE)
