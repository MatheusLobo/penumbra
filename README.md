# Screen Dimmer

Filtro escuro transparente para Windows 10 e 11. Ele escurece a tela além do
que o brilho do Windows e do monitor permite, e você continua clicando em tudo
normalmente.

*English: a lightweight, click-through dark overlay that dims your screen below
the minimum brightness of Windows and your monitor. Written in Rust.*

> **Estado atual: prova de conceito.** Funciona no monitor principal, com um slider.

## Como usar

1. Abra o `screen-dimmer.exe`. Não precisa instalar nada.
2. Arraste o slider para escurecer a tela, de 0% a 85%.
3. Feche a janela para remover o filtro.

O limite de 85% é proposital: a tela nunca fica totalmente preta.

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

- [ ] Vários monitores, com controle individual e global
- [ ] Ícone na bandeja do sistema
- [ ] Atalhos globais personalizáveis, com atalho de emergência
- [ ] Configurações salvas e início junto com o Windows

## Desenvolvimento

É preciso ter o [Rust](https://rustup.rs) instalado.

```
cargo test
cargo run
cargo build --release
```

| Arquivo | Conteúdo |
|---|---|
| `src/level.rs` | Regras do nível de escurecimento, sem dependência do Windows |
| `src/native/overlay.rs` | A janela do filtro |
| `src/native/panel.rs` | A janela com o slider |

## Licença

[MIT](LICENSE)
