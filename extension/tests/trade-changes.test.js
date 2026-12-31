import assert from "node:assert/strict";
import test from "node:test";
import {
  findCounteredTrade,
  findEndedTrades,
  findNewTrades,
  forgetOldCounters,
  readEnding,
  watchTrades,
} from "../trade-changes.js";

const buildTrade = (id, partnerId) => ({ id, user: { id: partnerId } });

test("finds new and ended trades", () => {
  const watchedTrades = watchTrades([buildTrade(1, 50)], [buildTrade(2, 60)]);
  const inboundTrades = [buildTrade(4, 80), buildTrade(3, 70), buildTrade(1, 50)];

  assert.deepEqual(findEndedTrades(watchedTrades, inboundTrades, []), ["2"]);
  const newTradeIds = findNewTrades(watchedTrades, inboundTrades).map((trade) => trade.id);
  assert.deepEqual(newTradeIds, [3, 4]);
});

test("alerts both directions when completed or expired", () => {
  for (const direction of ["inbound", "outbound"]) {
    assert.equal(readEnding("Completed", direction), "completed");
    assert.equal(readEnding("Expired", direction), "expired");
  }
});

test("stays quiet about your own choices", () => {
  assert.equal(readEnding("Declined", "outbound"), "declined");
  assert.equal(readEnding("Countered", "outbound"), "countered");
  assert.equal(readEnding("Declined", "inbound"), "quiet");
  assert.equal(readEnding("Countered", "inbound"), "quiet");
  assert.equal(readEnding("RejectedDueToError", "outbound"), "quiet");
});

test("keeps watching until Roblox is done", () => {
  for (const status of [undefined, "Open", "Pending", "Processing"]) {
    assert.equal(readEnding(status, "outbound"), "open");
  }
});

test("matches a counter to the same player, for ten minutes", () => {
  const watchedTrades = watchTrades([], [buildTrade(1, 50), buildTrade(2, 60)]);
  watchedTrades[1].counteredAt = 1000;

  assert.equal(findCounteredTrade(watchedTrades, 50), "1");
  assert.equal(findCounteredTrade(watchedTrades, 60), undefined);
  assert.deepEqual(findEndedTrades(watchedTrades, [], []), ["2"]);

  forgetOldCounters(watchedTrades, 1000 + 10 * 60 * 1000);
  assert.equal(findCounteredTrade(watchedTrades, 50), "1");
  forgetOldCounters(watchedTrades, 1001 + 10 * 60 * 1000);
  assert.deepEqual(Object.keys(watchedTrades), ["2"]);
});
