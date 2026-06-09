# Plan: Hover Tooltip Descriptions for All Info Stats

## Overview
Add hover tooltips to all `stat-cell` elements across the frontend so users can see a short description of each metric on hover.

## Stats Inventory

### Pool Stats Grid (`#stats-grid`)
| ID | Label | Description |
|---|---|---|
| `stat-b` | Liquidity (b) | Controls market depth and price sensitivity. Higher b = less price impact per trade. |
| `stat-max-loss` | Max Loss | Maximum possible loss the pool could face before fees. Equals b·ln(n) where n = number of outcomes. |
| `stat-fees` | Cumulative Fees | Total fees collected from all trades. Earned as revenue by the pool operator. |
| `stat-net-loss` | Net Max Loss | Max Loss minus Cumulative Fees. Shows remaining risk after fee income. |
| `stat-pool-cost` | Pool Cost | Current LMSR cost function value C(q) = b·ln(Σe^(qᵢ/b)). Represents the pool's current total liability — total user deposits not yet withdrawn. Not trade volume. |
| `stat-trades` | Trades | Total number of trades executed (buys + sells). |

### Portfolio Stats Grid (`#portfolio-stats`)
| ID | Label | Description |
|---|---|---|
| `ps-total-cost` | Total Cost | Total amount spent on all open positions (sum of buy costs minus sell refunds). |
| `ps-net-value` | Net Position Value | Current value of all positions if sold at market prices (sum of refund_for_sell for each position). |
| `ps-net-pnl` | Net P&L | Net Position Value minus Total Cost. Unrealized profit or loss across all positions. |

## Tasks
- [x] T1: Add tooltip CSS styles (custom tooltip on `.stat-cell:hover`)
- [x] T2: Add `data-tooltip` attribute to all 9 `stat-cell` elements with descriptions
- [x] T3: CSS-only approach — no JS needed

## Approach
**CSS-only tooltips** — use `data-tooltip` attribute + `::after` pseudo-element on hover. No JS needed, minimal footprint.

```css
.stat-cell {
    position: relative;         /* already has this implicitly from grid */
}
.stat-cell::after {
    content: attr(data-tooltip);
    position: absolute;
    /* styling: bg, color, padding, border-radius, z-index, etc. */
    /* hidden by default, shown on .stat-cell:hover */
    opacity: 0;
    pointer-events: none;
    transition: opacity 0.15s;
}
.stat-cell:hover::after {
    opacity: 1;
}
```

## Files to Modify
- `lmsr/lmsr-frontend/index.html` (CSS + HTML + no JS needed)
