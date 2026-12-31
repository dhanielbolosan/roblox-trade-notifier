const MAX_MILLISECONDS_WAITING_FOR_COUNTER = 10 * 60 * 1000;

export function watchTrades(inboundTrades, outboundTrades) {
  const watchedTrades = {};
  for (const trade of inboundTrades) {
    watchedTrades[trade.id] = { partnerId: trade.user.id, direction: "inbound" };
  }
  for (const trade of outboundTrades) {
    watchedTrades[trade.id] = { partnerId: trade.user.id, direction: "outbound" };
  }

  return watchedTrades;
}

export function findEndedTrades(watchedTrades, inboundTrades, outboundTrades) {
  const openIds = new Set([...inboundTrades, ...outboundTrades].map((trade) => String(trade.id)));

  return Object.keys(watchedTrades).filter(
    (tradeId) => !openIds.has(tradeId) && !watchedTrades[tradeId].counteredAt,
  );
}

export function findNewTrades(watchedTrades, inboundTrades) {
  return inboundTrades.filter((trade) => !watchedTrades[trade.id]).reverse();
}

export function findCounteredTrade(watchedTrades, partnerId) {
  return Object.keys(watchedTrades).find((tradeId) => {
    const trade = watchedTrades[tradeId];
    return trade.counteredAt && trade.partnerId === partnerId;
  });
}

export function forgetOldCounters(watchedTrades, now) {
  for (const [tradeId, trade] of Object.entries(watchedTrades)) {
    if (trade.counteredAt && now - trade.counteredAt > MAX_MILLISECONDS_WAITING_FOR_COUNTER) {
      delete watchedTrades[tradeId];
    }
  }
}

export function readEnding(status, direction) {
  if (status === "Completed" || status === "Expired") return status.toLowerCase();
  if (status === "Declined" || status === "Countered") {
    return direction === "outbound" ? status.toLowerCase() : "quiet";
  }
  if (status?.startsWith("Rejected")) return "quiet";

  return "open";
}
