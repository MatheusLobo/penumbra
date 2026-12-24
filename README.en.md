<img src="assets/penumbra.png" width="96" alt="">

# Penumbra

A transparent dark filter for Windows 10 and 11. It dims your screen below the
minimum brightness of Windows and your monitor, and you can still click on
everything behind it.

[Português](README.md)

![Penumbra panel with one monitor and two areas](assets/painel.png)

- Dims whole monitors or just part of the screen, each with its own level.
- Lives in the system tray and can start with Windows.
- A single `.exe` under 1 MB, with no installer and no internet access.

The interface is in Brazilian Portuguese for now.

Only need to dim web pages? See [Penumbra Lite](extension/README.en.md), for Chrome
and Firefox.

## Download

Get the `.zip` from the [latest release](https://github.com/MatheusLobo/penumbra/releases/latest)
and extract it to a permanent folder.

The executable is not signed yet, so Windows may show a SmartScreen warning the
first time. The `.zip` is built by GitHub Actions from this code.

## How to use

1. Open `penumbra.exe`.
2. Turn on a monitor's switch, or click **Nova área** (new area) and drag the
   mouse over part of the screen.
3. Use each slider to dim from 0% to 95%.
4. Click **Ajustar** (adjust) to move or resize an area, then press Enter.
5. Press **Ctrl + Alt + P** to pause or resume every filter.

Closing the window only hides the panel. Click the moon icon in the tray to open
it again, or right-click the icon and choose **Sair** to quit. To start Penumbra
automatically, turn on **Iniciar com o Windows** (start with Windows). It starts in
the tray with the filters paused: press **Ctrl + Alt + P** to turn them on as you
left them.

Where an area overlaps a dimmed monitor, the area's level applies. An area at 0%
keeps that part bright while the rest stays dark.

## Known limitations

- The filter darkens the image but does not reduce the monitor's backlight.
- The mouse cursor keeps its normal brightness.
- The Windows 11 Start menu and notification center may appear above the filter.
- The UAC prompt, the lock screen and exclusive fullscreen games are not dimmed.
- Screenshots may come out darkened.

## Development

Install [Rust](https://rustup.rs), then run `cargo test`, `cargo run` or
`cargo build --release`.

## License

[MIT](LICENSE)
