# Plan: Resolution Section — Pick Winner & Calculate Final PnL

## Overview
Add a "Resolution" section after Portfolio that allows picking a winning outcome and calculates final realized PnL per position and total. This is a **frontend-only** feature — no new backend endpoint needed. The resolution is computed client-side from existing trade logs and pool data.

## Design

### What happens when user picks a winner:
1. Each share of the winning outcome pays out $1.00
2. Each share of losing outcomes pays out $0.00
3. Final PnL per position = `(payout - total_cost)` where:
   - `payout = shares * $1.00` for winner, `payout = $0` for losers
   - `total_cost = sum of buy costs - sum of sell refunds` (already computed in portfolio)
4. Total Realized PnL = `sum of all position final PnLs`

### UI Layout
```
┌─────────────────────────────────────────────────────┐
│  Resolution                                          │
│  ─────────────────────────────────────────────────── │
│  [Select Winner ▼]   [Resolve]                       │
│                                                       │
│  Stats:  Total Payout | Total Cost | Realized P&L     │
│                                                       │
│  Table:                                               │
│  Position | Shares | Cost | Payout | Final P&L        │
│  Yes      | 25.00  | $12.50| $25.00| +$12.50 (green)  │
│  No       | 10.00  | $8.00 | $0.00 | -$8.00 (red)    │
│                                                       │
│  (empty state if no positions or not resolved yet)    │
└─────────────────────────────────────────────────────┘
```

## Tasks
- [x] T1: Add HTML section `#resolution-section` after Portfolio section (before Trade History)
- [x] T2: Add CSS styles for resolution section (winner select, resolve button, result stats grid, result table)
- [x] T3: Add JS `resolveMarket(outcome)` function — pure frontend calculation from trade logs
- [x] T4: Add JS `renderResolution()` function — renders result stats + table after resolution
- [x] T5: Add `Reset Resolution` on pool reset (clear resolution state)

## Data Flow
```
User clicks [Resolve] → JS reads trade_logs + pool.outcomes
  → Rebuilds positions (same as portfolio)
  → Calculates payout per position (winner: shares*1, losers: 0)
  → Calculates Final PnL = payout - totalCost
  → Renders stats grid + results table
```

No backend changes needed. All data already available in `poolData`.

## Files to Modify
- `lmsr/lmsr-frontend/index.html` — HTML + CSS + JS (single-file frontend)

## Notes
- Resolution is a local/frontend-only action. It doesn't mutate pool state.
- After resolution, user can still trade (resolution clears on next fetchPool cycle or stays visible until reset).
- The resolution section is hidden until user explicitly resolves (or shows winner selector only).
