# LMSR — Logarithmic Market Scoring Rule

Experimental implementation of Hanson's **Logarithmic Market Scoring Rule** (LMSR) as an automated market maker for binary prediction markets.

## Overview

LMSR is a popular market maker mechanism used in prediction markets. It provides:

- **Continuous price discovery** — prices always sum to 1.0
- **Bounded loss** — market maker's maximum loss is `b × ln(n)` where `b` is the liquidity parameter and `n` is the number of outcomes
- **Infinite liquidity** — traders can always buy/sell any outcome

### Core formulas

| Formula | Expression |
|---|---|
| Cost function | `C(q) = b × ln( Σ e^(qᵢ/b) )` |
| Price of outcome i | `pᵢ = e^(qᵢ/b) / Σ e^(qⱼ/b)` |
| Cost to buy | `C(q') - C(q)` where `q'` has shares added |
| Max market maker loss | `b × ln(n)` |

## Architecture

```
lmsr-core/       Core LMSR math (cost, pricing, buy/sell with fees)
lmsr-server/     Axum HTTP server serving REST API + static frontend
lmsr-frontend/   Single-page HTML/JS trading UI
```

## API

| Method | Endpoint | Description |
|---|---|---|
| GET | `/api/pool` | Get pool state, prices, fees |
| POST | `/api/buy` | Buy shares `{"outcome": "Yes", "amount": 10}` |
| POST | `/api/sell` | Sell shares `{"outcome": "Yes", "amount": 10}` |
| POST | `/api/preview/buy` | Preview buy cost & price impact |
| POST | `/api/preview/sell` | Preview sell refund & price impact |
| POST | `/api/liquidity` | Set liquidity parameter `{"liquidity": 100}` |
| POST | `/api/fee` | Set fee rate `{"fee_rate": 0.025}` |
| POST | `/api/reset` | Reset pool to defaults |

## Getting Started

```bash
# Build and run
cargo run -p lmsr-server

# Open in browser
open http://localhost:3000
```

## Run Tests

```bash
cargo test -p lmsr-core
```

## Tech Stack

- **Rust** (edition 2024) — core math + server
- **Axum** — async HTTP framework
- **Vanilla HTML/JS/CSS** — frontend (no build step)

## License

Experimental / educational use.
