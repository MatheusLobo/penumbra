// Desenhar uma área nova e ajustar uma que existe. Só entra na página quando a
// pessoa pede, e sai quando ela termina.
(() => {
  if (globalThis.penumbraLiteEdit) return;

  const core = globalThis.PenumbraCore;
  const t = (key) => chrome.i18n.getMessage(key);
  const GRIPS = ["n", "e", "s", "w", "ne", "se", "sw", "nw"];
  const ARROWS = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] };

  const CSS = `
    dialog {
      position: fixed; inset: 0; width: 100%; height: 100%;
      max-width: none; max-height: none; margin: 0; padding: 0; border: 0;
      background: transparent; outline: 0; overflow: hidden;
      font: 14px/1.4 system-ui, sans-serif; color: #f4f4f6;
      touch-action: none; user-select: none;
    }
    dialog::backdrop { background: transparent; }
    dialog.drawing { cursor: crosshair; }
    [hidden] { display: none !important; }
    .box {
      position: absolute; box-sizing: border-box; cursor: move;
      border: 2px solid #ffc45c; box-shadow: 0 0 0 1px #1e1e26;
    }
    .drawing .box { cursor: crosshair; }
    .drawing .grip { display: none; }
    .grip { position: absolute; width: 14px; height: 14px; margin: -8px; }
    .grip::after {
      content: ""; position: absolute; inset: 2px; border-radius: 3px;
      background: #ffc45c; box-shadow: 0 0 0 1px #1e1e26;
    }
    .n, .s { left: 50%; cursor: ns-resize; }
    .e, .w { top: 50%; cursor: ew-resize; }
    .n, .ne, .nw { top: 0; } .s, .se, .sw { top: 100%; }
    .w, .nw, .sw { left: 0; } .e, .ne, .se { left: 100%; }
    .ne, .sw { cursor: nesw-resize; } .nw, .se { cursor: nwse-resize; }
    .bar {
      position: absolute; left: 50%; bottom: 24px; transform: translateX(-50%);
      box-sizing: border-box; max-width: calc(100% - 24px);
      display: flex; flex-wrap: wrap; align-items: center; justify-content: center; gap: 10px;
      padding: 10px 14px; border-radius: 12px; cursor: default;
      background: #1e1e26; box-shadow: 0 6px 24px rgb(0 0 0 / 50%), 0 0 0 1px #444454;
    }
    .bar p { margin: 0; }
    .bar label { display: flex; align-items: center; gap: 10px; }
    .bar output { min-width: 3em; font-variant-numeric: tabular-nums; }
    input { width: 160px; margin: 0; accent-color: #ffc45c; cursor: pointer; }
    button {
      font: inherit; padding: 6px 14px; border: 0; border-radius: 8px; cursor: pointer;
      background: #444454; color: inherit;
    }
    button.primary { background: #ffc45c; color: #221c10; }
    :is(input, button):focus-visible { outline: 2px solid #f4f4f6; outline-offset: 2px; }
  `;

  function element(name, properties = {}, ...children) {
    const node = Object.assign(document.createElement(name), properties);
    node.append(...children);
    return node;
  }

  // Cada mudança é salva na hora. Assim a área não se perde se a pessoa abrir o
  // painel ou sair da página sem clicar em "Pronto".
  const send = (type, area) => chrome.runtime.sendMessage({ type, area });

  let close = null;
  /** Fecha sem desfazer nada. O painel usa ao abrir, para os dois não brigarem. */
  globalThis.penumbraLiteCloseEditor = () => close?.();

  /** `area` sem `rect` é uma área nova, que a pessoa ainda vai desenhar. */
  globalThis.penumbraLiteEdit = (state, area) => {
    close?.();
    const original = area.rect && { ...area };

    const box = element("div", { className: "box" });
    box.append(...GRIPS.map((grip) => element("div", { className: `grip ${grip}` })));
    const slider = element("input", { type: "range", min: 0, max: core.MAX_LEVEL, value: area.level });
    const output = element("output");
    const cancel = element("button", { textContent: t("cancel"), onclick: undo });
    const done = element("button", {
      className: "primary",
      textContent: t("done"),
      onclick: () => close(),
    });
    const hint = element("p", { textContent: t("drawHint") });
    const level = element("label", {}, element("span", { textContent: t("level") }), slider, output);
    const bar = element("div", { className: "bar" }, hint, level, cancel, done);
    const dialog = element("dialog", { ariaLabel: t("editorTitle") }, box, bar);

    const host = document.createElement("penumbra-lite-editor");
    host.style.setProperty("all", "initial", "important");
    host.attachShadow({ mode: "closed" }).append(element("style", { textContent: CSS }), dialog);
    document.documentElement.append(host);

    function draw() {
      const drawing = !area.placed;
      dialog.classList.toggle("drawing", drawing);
      box.hidden = !area.rect;
      hint.hidden = !drawing;
      level.hidden = done.hidden = drawing;
      output.textContent = `${area.level}%`;
      if (!area.rect) return;
      const { left, top, right, bottom } = area.rect;
      box.style.left = `${left * 100}%`;
      box.style.top = `${top * 100}%`;
      box.style.width = `${(right - left) * 100}%`;
      box.style.height = `${(bottom - top) * 100}%`;
      const { placed, ...preview } = area;
      globalThis.penumbraLite.apply(core.pieces(core.withArea(state, preview)));
    }

    const point = (event) => ({ x: event.clientX / innerWidth, y: event.clientY / innerHeight });
    const min = () => ({ x: core.MIN_SIZE / innerWidth, y: core.MIN_SIZE / innerHeight });

    let drag = null;
    dialog.addEventListener("pointerdown", (event) => {
      if (event.button !== 0 || bar.contains(event.target)) return;
      if (area.placed && event.target === dialog) return;
      event.preventDefault();
      dialog.setPointerCapture(event.pointerId);
      const grip = GRIPS.find((name) => event.target.classList.contains(name));
      drag = { from: point(event), rect: area.rect, grip };
    });
    dialog.addEventListener("pointermove", (event) => {
      if (!drag) return;
      const to = point(event);
      const [dx, dy] = [to.x - drag.from.x, to.y - drag.from.y];
      if (!area.placed) area.rect = core.fromCorners(drag.from, to);
      else if (drag.grip) area.rect = core.resize(drag.rect, drag.grip, dx, dy, min());
      else area.rect = core.move(drag.rect, dx, dy);
      draw();
    });
    const save = () => {
      const { placed, ...result } = area;
      send("save-area", result);
    };
    const endDrag = () => {
      if (!drag) return;
      drag = null;
      if (area.placed) save();
      if (area.placed || !area.rect) return;
      const { left, top, right, bottom } = area.rect;
      // Um clique sem arrastar não cria uma área: a pessoa pode tentar de novo.
      if (right - left < min().x || bottom - top < min().y) {
        area.rect = null;
        globalThis.penumbraLite.apply(core.pieces(state));
      } else {
        area.placed = true;
        save();
      }
      draw();
      if (area.placed) slider.focus();
    };
    dialog.addEventListener("pointerup", endDrag);
    dialog.addEventListener("pointercancel", endDrag);

    slider.addEventListener("input", () => {
      area.level = core.clampLevel(slider.value);
      draw();
    });
    slider.addEventListener("change", save);

    dialog.addEventListener("keydown", (event) => {
      // Os atalhos do site não devem reagir ao que é digitado aqui.
      event.stopPropagation();
      if (!area.placed) return;
      if (event.key === "Enter" && event.target.localName !== "button") {
        event.preventDefault();
        close();
      }
      const arrow = ARROWS[event.key];
      if (!arrow || event.target === slider) return;
      event.preventDefault();
      const [dx, dy] = [(arrow[0] * 10) / innerWidth, (arrow[1] * 10) / innerHeight];
      area.rect = event.shiftKey
        ? core.resize(area.rect, "se", dx, dy, min())
        : core.move(area.rect, dx, dy);
      draw();
      save();
    });
    dialog.addEventListener("cancel", (event) => {
      event.preventDefault();
      undo();
    });

    close = () => {
      close = null;
      host.remove();
      if (!area.placed) globalThis.penumbraLite.apply(core.pieces(state));
    };

    /** Volta ao que era antes: a área como estava, ou nenhuma se ela é nova. */
    function undo() {
      if (original) send("save-area", original);
      else if (area.placed) send("remove-area", area);
      close();
      globalThis.penumbraLite.apply(core.pieces(state));
    }

    area.placed = Boolean(area.rect);
    draw();
    dialog.showModal();
    if (area.placed) slider.focus();
  };
})();
