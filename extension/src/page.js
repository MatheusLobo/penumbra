// Desenha o filtro na página. Só é colocado nas páginas que têm filtro.
(() => {
  if (globalThis.penumbraLite) return;

  // `all: initial` impede o CSS do site de mexer no filtro.
  const HOST_STYLE = {
    all: "initial",
    display: "block",
    position: "fixed",
    inset: "0",
    "pointer-events": "none",
  };

  let parts = [];
  let host = null;
  let root = null;

  // Alinha aos pixels da tela, para não aparecer uma fresta entre dois pedaços.
  function snap(fraction, size) {
    return Math.round(fraction * size * devicePixelRatio) / devicePixelRatio;
  }

  function draw() {
    const boxes = parts.map((part) => {
      const left = snap(part.left, innerWidth);
      const top = snap(part.top, innerHeight);
      const box = document.createElement("div");
      box.style.cssText = `position:absolute;left:${left}px;top:${top}px;
        width:${snap(part.right, innerWidth) - left}px;
        height:${snap(part.bottom, innerHeight) - top}px;
        background:rgb(0 0 0 / ${part.level}%)`;
      return box;
    });
    root.replaceChildren(...boxes);
  }

  /** Fica por cima de tudo, inclusive de vídeos em tela cheia e de diálogos. */
  function raise() {
    if (!host?.isConnected) return;
    if (host.matches(":popover-open")) host.hidePopover();
    host.showPopover();
  }

  function attach() {
    // Logo no início do carregamento a página ainda pode estar vazia.
    if (!(document.documentElement instanceof HTMLElement)) return;
    document.documentElement.append(host);
    observer.observe(document.documentElement, { childList: true });
    raise();
  }

  // Alguns sites trocam o conteúdo todo da página e levam o filtro junto.
  const observer = new MutationObserver(() => {
    if (host && !host.isConnected) attach();
  });

  function show() {
    if (!host) {
      host = document.createElement("penumbra-lite");
      host.popover = "manual";
      host.setAttribute("aria-hidden", "true");
      for (const [name, value] of Object.entries(HOST_STYLE)) {
        host.style.setProperty(name, value, "important");
      }
      root = host.attachShadow({ mode: "closed" });
      observer.observe(document, { childList: true });
      addEventListener("resize", draw);
      addEventListener("beforeprint", hideForPrint);
      addEventListener("afterprint", showAfterPrint);
      document.addEventListener("fullscreenchange", raise);
      document.addEventListener("toggle", onToggle, true);
      attach();
    }
    draw();
  }

  function remove() {
    if (!host) return;
    observer.disconnect();
    removeEventListener("resize", draw);
    removeEventListener("beforeprint", hideForPrint);
    removeEventListener("afterprint", showAfterPrint);
    document.removeEventListener("fullscreenchange", raise);
    document.removeEventListener("toggle", onToggle, true);
    host.remove();
    host = root = null;
  }

  const hideForPrint = () => host.style.setProperty("display", "none", "important");
  const showAfterPrint = () => host.style.setProperty("display", "block", "important");

  function onToggle({ target, newState }) {
    const isNewOnTop = newState === "open" && (target.popover || target.localName === "dialog");
    if (isNewOnTop && target.localName !== "penumbra-lite") raise();
  }

  globalThis.penumbraLite = {
    apply(newParts) {
      parts = newParts;
      if (parts.length > 0) show();
      else remove();
    },
  };
})();
