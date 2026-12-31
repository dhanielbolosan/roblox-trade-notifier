(() => {
  const MAX_PARENTS = 16;

  function findProperty(element, name) {
    const fiberName = Object.keys(element).find((key) => key.startsWith("__reactFiber$"));
    let fiber = element[fiberName];
    for (let parents = 0; fiber && parents < MAX_PARENTS; parents++) {
      if (fiber.memoizedProps?.[name]) return fiber.memoizedProps[name];
      fiber = fiber.return;
    }
  }

  document.addEventListener("notifier:read-trades", () => {
    for (const row of document.querySelectorAll(".trade-row")) {
      const tradeId = findProperty(row, "trade")?.id;
      if (tradeId) row.dataset.notifierTradeId = tradeId;
      else delete row.dataset.notifierTradeId;
    }

    for (const offer of document.querySelectorAll(".trade-list-detail-offer")) {
      const card = offer.querySelector(".item-card-container");
      const robux = card && findProperty(card, "offer")?.robux;
      if (Number.isInteger(robux)) offer.dataset.notifierRobux = robux;
      else delete offer.dataset.notifierRobux;
    }
  });
})();
