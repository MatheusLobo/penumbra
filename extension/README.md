# Penumbra Lite

[Penumbra](../README.md) for Chrome and Firefox. It dims web pages, and you can
still click on everything behind the filter.

[Português](README.pt-BR.md)

<img src="../assets/lite.png" width="340" alt="Penumbra Lite panel with the whole page and one area">

- Dims the whole page or just part of it, each with its own level.
- Applies to every tab. With **Separate tabs**, each tab keeps its own filter.
- No internet access, and it does not store the sites you visit.

The interface is in English and Brazilian Portuguese.

## Install

The extension is not in the stores yet. To try it, build the folders with
[Node.js](https://nodejs.org) 22 or newer:

```
cd extension
npm run build
```

**Chrome, Edge, Brave and other Chromium browsers** (120 or newer): open
`chrome://extensions`, turn on **Developer mode**, click **Load unpacked** and
choose `dist/chrome`. Keep the folder, because the browser runs from it.

**Firefox** (142 or newer): open `about:debugging#/runtime/this-firefox`, click
**Load Temporary Add-on** and choose `dist/firefox/manifest.json`. Firefox removes
it when it closes, because it only keeps extensions signed by Mozilla.

## How to use

1. Click the moon icon. If you can't see it, look in the extensions menu.
2. Turn on **Whole page**, or click **New area** and drag the mouse.
3. Choose a level from 0% to 95%.
4. Click **Adjust** to move or resize an area. Enter confirms and Esc undoes it.
   The arrow keys also move the area.
5. Press **Alt + P** to pause or resume everything. You can change this shortcut
   in the browser's extensions page.

Where an area overlaps a dimmed page, the area's level applies. An area at 0% keeps
that part bright while the rest stays dark.

### Separate tabs

When this is off, every tab has the same filter, and it is still there when you
reopen the browser.

When it is on, each tab starts with the common filter and gets its own
once you change something in it. That filter survives reloads and moving to another
site, and is forgotten when the tab or the browser closes.

## Known limitations

- Browser toolbars, internal pages and the extension store are not dimmed. Use the
  [Windows app](../README.md) for that.
- The scrollbar and the mouse cursor keep their normal brightness.
- An area is fixed to the window and does not scroll with the text.

## Permissions

The browser warns that the extension can read and change data on all sites. It needs
that to draw the filter on any page. The code does not read page content or send
anything. Your choices stay in your browser.

## Development

```
npm install
npm test
npm run lint
npm run package
```

`npm run package` creates the store `.zip` files in `dist`.

| File | Contents |
|---|---|
| `src/core.js` | Level rules and rectangle math |
| `src/store.js` | Saved choices |
| `src/background.js` | Decides which tabs get the filter |
| `src/page.js` | The filter drawn on the page |
| `src/editor.js` | Drawing and adjusting an area with the mouse |
| `src/popup.*` | The panel |
| `build.mjs` | Builds the version for each browser |

## License

[MIT](../LICENSE)
