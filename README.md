<img src="assets/penumbra.png" width="96" alt="">

# Penumbra

A transparent dark filter for Windows 10 and 11. It dims your screen below the
minimum brightness of Windows and your monitor, and you can still click on
everything behind it. It can also change contrast and colors to make the screen
easier to see.

[Português](README.pt-BR.md)

![Penumbra panel with one monitor and two areas](assets/panel.png)

- Dims whole monitors or just part of the screen, each with its own level.
- Raises contrast, helps with color blindness, inverts colors and more.
- Lives in the system tray and can start with Windows.
- A single `.exe` under 1 MB, with no installer and no internet access.

The app is in English, or in Portuguese when Windows is in Portuguese.

Only need to dim web pages? See [Penumbra Lite](extension/README.md), for Chrome
and Firefox.

## Download

Get the `.zip` from the [latest release](https://github.com/MatheusLobo/penumbra/releases/latest)
and extract it to a permanent folder.

The executable is not signed yet, so Windows may show a SmartScreen warning the
first time. The `.zip` is built by GitHub Actions from this code.

## How to use

1. Open `penumbra.exe`.
2. Turn on a monitor's switch, or click **New area** and drag the mouse
   over part of the screen.
3. Use each slider to dim from 0% to 95%.
4. Click **Adjust** to move or resize an area, then press Enter.
5. Press **Ctrl + Alt + P** to pause or resume every filter.

### See better

![See better tab with contrast, warm light and color blindness on](assets/see-better.png)

The **See better** tab changes the whole screen, on every monitor:

| Setting | What it does |
|---|---|
| Contrast | Sets light and dark further apart |
| Brighten | Brings out detail in dark images |
| Vivid colors | Makes colors stronger |
| Warm light | Less blue, softer at night |
| Color blindness | Shifts the color you see least (red, green or blue) into ones you can tell apart |
| Invert colors | White backgrounds turn black, and a blue link stays blue |
| Grayscale | Removes color from the screen |

They can be combined with each other and with dimming. **Ctrl + Alt + P** pauses
them too. These settings are for comfort and do not replace an eye exam.

### Good to know

Closing the window only hides the panel. Click the moon icon in the tray to open
it again, or right-click the icon and choose **Quit**. To start Penumbra
automatically, turn on **Start with Windows**. It starts in
the tray with the filters paused: press **Ctrl + Alt + P** to turn them on as you
left them.

Penumbra remembers your choices in `%APPDATA%\Penumbra\settings.json`.

Where an area overlaps a dimmed monitor, the area's level applies. An area at 0%
keeps that part bright while the rest stays dark.

The 95% limit is on purpose: the screen never goes completely black.

## Known limitations

- The filter darkens the image but does not reduce the monitor's backlight.
- The mouse cursor keeps its normal brightness.
- The Windows 11 Start menu and notification center may appear above the filter.
- The UAC prompt, the lock screen and exclusive fullscreen games are not dimmed.
- **See better** cannot be limited to one monitor or area. Windows applies it to
  the whole screen.
- Do not use **See better** together with Windows Magnifier or Windows color
  filters: they change the same colors and may conflict.
- Screenshots may come out darkened.

## What's next

- [ ] Customizable shortcuts to toggle, brighten and dim
- [ ] One control for every filter at once

## Development

You need [Rust](https://rustup.rs).

```
cargo test
cargo run
cargo build --release
```

| File | Contents |
|---|---|
| `src/level.rs` | Dimming level rules |
| `src/vision.rs` | Color math for the See better tab |
| `src/geometry.rs` | Rectangle math |
| `src/settings.rs` | Choices saved as JSON |
| `src/texts.rs` | Interface texts in each language |
| `src/native/panel.rs` | The control panel |
| `src/native/vision_tab.rs` | The See better tab |
| `src/native/effect.rs` | Applying colors to the whole screen |
| `src/native/tray.rs` | The tray icon and its menu |
| `src/native/autostart.rs` | Starting with Windows |
| `src/native/theme.rs` | Colors and control drawing |
| `src/native/overlay.rs` | The filter window and adjusting it with the mouse |
| `src/native/selector.rs` | The screen for drawing an area |
| `src/native/monitors.rs` | The list of monitors |

`level.rs`, `vision.rs`, `geometry.rs` and `settings.rs` do not depend on Windows,
so `cargo test` runs on any system.

Found a problem or have an idea? Open an
[issue](https://github.com/MatheusLobo/penumbra/issues). For problems, include
your Windows version and how many monitors you use.

To translate Penumbra, add your language to `src/texts.rs`.

See the [changelog](CHANGELOG.md) for what changed in each version.

## License

[MIT](LICENSE)
