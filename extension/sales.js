const MAX_SALE_AGE_MILLISECONDS = 5 * 60 * 1000;

export function findNewSales(sales, reportedSaleTimes, now) {
  return sales.filter((sale) => {
    const isRecent = now - Date.parse(sale.created) < MAX_SALE_AGE_MILLISECONDS;
    return isRecent && sale.details?.type === "Asset" && !reportedSaleTimes.includes(sale.created);
  });
}

export function readSale(sale) {
  return { name: sale.details.name, robuxAfterTax: sale.currency.amount };
}
