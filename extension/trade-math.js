const PERCENT_AFTER_TAX = 70;
const FULL_BAR_ROBUX = 500000;
const SMALL_CHANGE_ROBUX = 80;

export function robuxAfterTax(robux) {
  return Math.floor((robux * PERCENT_AFTER_TAX + 50) / 100);
}

export function addTotals(items, robux) {
  return {
    rap: items.reduce((total, item) => total + item.rap, robux),
    value: items.reduce((total, item) => total + item.value, robux),
  };
}

export function findGain(give, get) {
  const robux = get - give;

  return { robux, percent: give > 0 ? (robux / give) * 100 : null };
}

export function findBarFill(robux) {
  const fill =
    Math.log1p(Math.abs(robux) / SMALL_CHANGE_ROBUX) / Math.log1p(FULL_BAR_ROBUX / SMALL_CHANGE_ROBUX);

  return Math.min(fill, 1);
}

export function formatNumber(number) {
  return number.toLocaleString("en-US");
}

function findSign(number) {
  return number < 0 ? "−" : "+";
}

export function formatChange(number) {
  return `${findSign(number)}${formatNumber(Math.abs(number))}`;
}

export function formatPercent(percent) {
  return percent === null ? "" : `${findSign(percent)}${Math.abs(percent).toFixed(1)}%`;
}
