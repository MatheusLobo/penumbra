# Penumbra Lite

[Penumbra](../README.en.md) for Chrome and Firefox. It dims web pages, and you can
still click on everything behind the filter.

[Português](README.md)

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
4. Click **Adjust** to move or resize an area. Enter confirms and Esc cancels.
5. Press **Alt + P** to pause or resume everything.

With **Separate tabs** on, each tab starts with the common filter and gets its own
once you change something in it. That filter survives reloads and moving to another
site, and is forgotten when the tab or the browser closes.

## Known limitations

- Browser toolbars, internal pages and the extension store are not dimmed. Use the
  [Windows app](../README.en.md) for that.
- The scrollbar and the mouse cursor keep their normal brightness.
- An area is fixed to the window and does not scroll with the text.

## Permissions

The browser warns that the extension can read and change data on all sites. It needs
that to draw the filter on any page. The code does not read page content or send
anything. Your choices stay in your browser.

## License

[MIT](../LICENSE)
