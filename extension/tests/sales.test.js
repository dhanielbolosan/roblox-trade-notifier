import assert from "node:assert/strict";
import test from "node:test";
import { findNewSales, readSale } from "../sales.js";

const NOW = Date.parse("2027-01-01T12:00:00Z");

function buildSale(name, created, type = "Asset") {
  return { created, details: { name, type }, currency: { amount: 700, type: "Robux" } };
}

test("finds recent item sales that weren't reported", () => {
  const sales = [
    buildSale("new", "2027-01-01T11:58:00Z"),
    buildSale("reported", "2027-01-01T11:57:00Z"),
    buildSale("old", "2027-01-01T11:50:00Z"),
    buildSale("pass", "2027-01-01T11:58:00Z", "GamePass"),
  ];

  const newSales = findNewSales(sales, ["2027-01-01T11:57:00Z"], NOW);

  assert.deepEqual(
    newSales.map((sale) => sale.details.name),
    ["new"],
  );
  assert.deepEqual(readSale(newSales[0]), { name: "new", robuxAfterTax: 700 });
});
