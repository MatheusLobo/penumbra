// Regras do filtro, sem depender do navegador. Fica em um objeto global porque
// é usado tanto por módulos (fundo e painel) quanto por scripts de página.
//
// Um retângulo guarda frações da janela (0 a 1). Assim a área continua no mesmo
// lugar da tela quando a janela muda de tamanho ou a página recebe zoom.
(() => {
  /** Limite de segurança, igual ao do app: a página nunca fica toda preta. */
  const MAX_LEVEL = 95;
  /** Menor lado de uma área, em pixels. */
  const MIN_SIZE = 24;
  const WHOLE_PAGE = { left: 0, top: 0, right: 1, bottom: 1 };

  const clamp = (value, min, max) => Math.min(Math.max(value, min), max);
  const clampLevel = (level) => clamp(Math.round(Number(level) || 0), 0, MAX_LEVEL);

  const emptyState = () => ({ page: { enabled: false, level: 50 }, areas: [] });

  /** Retângulo entre dois cantos opostos, em qualquer ordem, dentro da janela. */
  function fromCorners(a, b) {
    const [ax, ay, bx, by] = [a.x, a.y, b.x, b.y].map((value) => clamp(value, 0, 1));
    return {
      left: Math.min(ax, bx),
      top: Math.min(ay, by),
      right: Math.max(ax, bx),
      bottom: Math.max(ay, by),
    };
  }

  /** Move sem mudar o tamanho e sem sair da janela. */
  function move(rect, dx, dy) {
    const x = clamp(dx, -rect.left, 1 - rect.right);
    const y = clamp(dy, -rect.top, 1 - rect.bottom);
    return {
      left: rect.left + x,
      top: rect.top + y,
      right: rect.right + x,
      bottom: rect.bottom + y,
    };
  }

  /** Arrasta as bordas citadas em `grip` ("n", "se"...), respeitando o mínimo. */
  function resize(rect, grip, dx, dy, min) {
    const result = { ...rect };
    if (grip.includes("w")) result.left = clamp(rect.left + dx, 0, Math.max(0, rect.right - min.x));
    if (grip.includes("e")) result.right = clamp(rect.right + dx, Math.min(1, rect.left + min.x), 1);
    if (grip.includes("n")) result.top = clamp(rect.top + dy, 0, Math.max(0, rect.bottom - min.y));
    if (grip.includes("s")) result.bottom = clamp(rect.bottom + dy, Math.min(1, rect.top + min.y), 1);
    return result;
  }

  /** O que sobra de `rect` depois de recortar `hole`: de zero a quatro partes. */
  function subtract(rect, hole) {
    const left = Math.max(rect.left, hole.left);
    const right = Math.min(rect.right, hole.right);
    const top = Math.max(rect.top, hole.top);
    const bottom = Math.min(rect.bottom, hole.bottom);
    if (left >= right || top >= bottom) return [rect];
    return [
      { ...rect, bottom: top },
      { ...rect, top: bottom },
      { left: rect.left, right: left, top, bottom },
      { left: right, right: rect.right, top, bottom },
    ].filter((part) => part.left < part.right && part.top < part.bottom);
  }

  /**
   * Retângulos sem sobreposição que desenham o filtro. Como no app, uma área
   * recorta o que está antes dela, então os níveis nunca se somam.
   */
  function pieces(state) {
    const filters = [{ ...state.page, rect: WHOLE_PAGE }, ...state.areas].filter((f) => f.enabled);
    return filters.flatMap((filter, index) => {
      const level = clampLevel(filter.level);
      if (level === 0) return [];
      return filters
        .slice(index + 1)
        .reduce((parts, later) => parts.flatMap((part) => subtract(part, later.rect)), [filter.rect])
        .map((rect) => ({ ...rect, level }));
    });
  }

  /** O primeiro número livre depois do maior, para dar nome à próxima área. */
  const nextNumber = (state) => Math.max(0, ...state.areas.map((area) => area.number)) + 1;

  /** Troca a área de mesmo número ou acrescenta uma nova. */
  function withArea(state, area) {
    const known = state.areas.some(({ number }) => number === area.number);
    const areas = known
      ? state.areas.map((old) => (old.number === area.number ? area : old))
      : [...state.areas, area];
    return { ...state, areas };
  }

  const withoutArea = (state, { number }) => ({
    ...state,
    areas: state.areas.filter((area) => area.number !== number),
  });

  globalThis.PenumbraCore = {
    MAX_LEVEL,
    MIN_SIZE,
    clampLevel,
    emptyState,
    fromCorners,
    move,
    resize,
    pieces,
    nextNumber,
    withArea,
    withoutArea,
  };
})();
