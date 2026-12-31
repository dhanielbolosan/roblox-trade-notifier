import assert from "node:assert/strict";
import test from "node:test";
import {
  addTotals,
  findBarFill,
  findGain,
  formatChange,
  formatPercent,
  robuxAfterTax,
} from "../trade-math.js";

test("takes 30% off Robux you get", () => {
  assert.equal(robuxAfterTax(1000), 700);
  assert.equal(robuxAfterTax(1), 1);
  assert.equal(robuxAfterTax(0), 0);
});

test("adds items and Robux", () => {
  const items = [
    { rap: 900, value: 1000 },
    { rap: 50, value: 50 },
  ];

  assert.deepEqual(addTotals(items, 100), { rap: 1050, value: 1150 });
});

test("finds the gain", () => {
  assert.deepEqual(findGain(1000, 1100), { robux: 100, percent: 10 });
  assert.deepEqual(findGain(1000, 900), { robux: -100, percent: -10 });
  assert.deepEqual(findGain(0, 900), { robux: 900, percent: null });
});

test("shows gains with a sign", () => {
  assert.equal(formatChange(4500), "+4,500");
  assert.equal(formatChange(-300), "−300");
  assert.equal(formatChange(0), "+0");
  assert.equal(formatPercent(5.26), "+5.3%");
  assert.equal(formatPercent(0), "+0.0%");
  assert.equal(formatPercent(null), "");
});

test("fills the bar by the amount gained or lost", () => {
  assert.equal(findBarFill(0), 0);
  assert.equal(Math.round(findBarFill(500) * 100), 23);
  assert.equal(findBarFill(-5000), findBarFill(5000));
  assert.equal(findBarFill(500000), 1);
  assert.equal(findBarFill(2000000), 1);
});
