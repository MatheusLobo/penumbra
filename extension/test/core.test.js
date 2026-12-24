import assert from "node:assert/strict";
import { test } from "node:test";
import "../src/core.js";

const core = globalThis.PenumbraCore;
const rect = (left, top, right, bottom) => ({ left, top, right, bottom });
const area = (number, level, ...sides) => ({ number, level, enabled: true, rect: rect(...sides) });
const state = (level, ...areas) => ({ page: { enabled: level !== null, level: level ?? 50 }, areas });

/** Os níveis que cobrem um ponto. */
const levelsAt = (parts, x, y) =>
  parts
    .filter((p) => x >= p.left && x < p.right && y >= p.top && y < p.bottom)
    .map((p) => p.level);

test("o nível respeita o limite seguro", () => {
  assert.equal(core.clampLevel(100), core.MAX_LEVEL);
  assert.equal(core.clampLevel(-5), 0);
  assert.equal(core.clampLevel("40"), 40);
  assert.equal(core.pieces(state(100))[0].level, core.MAX_LEVEL);
});

test("sem nada ligado não há o que desenhar", () => {
  assert.deepEqual(core.pieces(core.emptyState()), []);
  assert.deepEqual(core.pieces(state(0)), []);
});

test("a última área vence e os níveis nunca se somam", () => {
  const parts = core.pieces(
    state(40, area(1, 70, 0.2, 0.2, 0.6, 0.6), area(2, 90, 0.4, 0.4, 0.8, 0.8)),
  );
  for (let x = 0.05; x < 1; x += 0.1) {
    for (let y = 0.05; y < 1; y += 0.1) {
      const inside = (from, to) => x > from && x < to && y > from && y < to;
      const expected = inside(0.4, 0.8) ? 90 : inside(0.2, 0.6) ? 70 : 40;
      assert.deepEqual(levelsAt(parts, x, y), [expected], `ponto ${x}, ${y}`);
    }
  }
});

test("uma área em 0% deixa aquele pedaço claro", () => {
  const parts = core.pieces(state(80, area(1, 0, 0.25, 0.25, 0.75, 0.75)));
  assert.deepEqual(levelsAt(parts, 0.5, 0.5), []);
  assert.deepEqual(levelsAt(parts, 0.1, 0.5), [80]);
});

test("uma área desligada não recorta a página", () => {
  const off = { ...area(1, 0, 0.25, 0.25, 0.75, 0.75), enabled: false };
  assert.equal(core.pieces(state(80, off)).length, 1);
});

test("aceita arraste em qualquer direção e para na borda", () => {
  const expected = rect(0.25, 0, 0.5, 0.75);
  assert.deepEqual(core.fromCorners({ x: 0.5, y: 0.75 }, { x: 0.25, y: -3 }), expected);
});

test("mover não muda o tamanho nem sai da janela", () => {
  assert.deepEqual(core.move(rect(0.25, 0.25, 0.5, 0.5), 5, -5), rect(0.75, 0, 1, 0.25));
});

test("redimensionar respeita o tamanho mínimo e a janela", () => {
  const min = { x: 0.125, y: 0.125 };
  const start = rect(0.25, 0.25, 0.5, 0.5);
  assert.deepEqual(core.resize(start, "se", 9, 9, min), rect(0.25, 0.25, 1, 1));
  assert.deepEqual(core.resize(start, "nw", 9, 9, min), rect(0.375, 0.375, 0.5, 0.5));
  assert.deepEqual(core.resize(start, "e", -9, 9, min), rect(0.25, 0.25, 0.375, 0.5));
});

test("troca a área de mesmo número e acrescenta ou tira as outras", () => {
  const one = state(null, area(1, 10, 0, 0, 1, 1));
  assert.equal(core.nextNumber(one), 2);
  assert.equal(core.withArea(one, area(1, 30, 0, 0, 1, 1)).areas[0].level, 30);
  assert.equal(core.withArea(one, area(2, 30, 0, 0, 1, 1)).areas.length, 2);
  assert.deepEqual(core.withoutArea(one, { number: 1 }).areas, []);
});
