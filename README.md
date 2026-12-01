# AgentVault 🏛️
### Self-Replenishing Autonomous Treasury & Keeper Revenue Recycling Protocol for AI Agents on Stellar Soroban

[![Stellar Mainnet Protocol 30](https://img.shields.io/badge/Stellar-Protocol%2030-blue)](https://stellar.org)
[![Soroban SDK v27.0.2](https://img.shields.io/badge/Soroban-27.0.2-purple)](https://soroban.stellar.org)
[![License: MIT](https://img.shields.io/badge/License-MIT-green.svg)](LICENSE)
[![Zero Drain Risk](https://img.shields.io/badge/Security-Zero%20Hot%20Drain%20Risk-emerald)](https://github.com/SorobanAgents/agentvault)

> **AgentVault permanently resolves the AI Agent Economic Custody Paradox.** Instead of placing master funds in hot wallet keypairs vulnerable to 1-shot prompt injection drains, 100% of external task & x402 micropayment revenue flows into an immutable Soroban vault.
> 
> Operational allowances are autonomously renewed (79.5%), human master profits are swept directly into cold storage (20.0%), and decentralized keeper bots earn a 0.5% incentive tip for triggering the rebalance.

---

## 🌟 Live Interactive Showcase & Radar
Explore the live dApp and real-time keeper rebalance simulator:  
👉 **[https://sorobanagents.github.io/agentvault/](https://sorobanagents.github.io/agentvault/)**

---

## 💡 The Problem: The Economic Custody Paradox
1. **The Hot Key Threat:** If an autonomous AI agent holds full custody of its earnings, a single malicious jailbreak or prompt injection attack can drain 100% of the funds to an attacker's address.
2. **The Manual Leash:** If a human operator has to manually monitor gas balances and transfer XLM/USDC daily, the agent is **not autonomous**—it is crippled whenever the human sleeps or travels.

## 🛡️ The Solution: AgentVault Keeper Architecture
```
                               +-----------------------------+
                               | External Task / x402 Revenue|
                               +--------------+--------------+
                                              |
                                              v
                              +-------------------------------+
                              |    AgentVault Smart Contract  |
                              +---------------+---------------+
                                              |
                    +-------------------------+-------------------------+
                    | (79.5% Allowance)       | (20.0% Cold Reserve)    | (0.5% Keeper Tip)
                    v                         v                         v
       +-------------------------+ +---------------------+ +----------------------+
       | Agent Scoped Allowance  | | Human Cold Vault    | | Autonomous Keeper    |
       | (Hot Operational Limit) | | (Immutable Storage) | | (Transaction Trigger)|
       +-------------------------+ +---------------------+ +----------------------+
```

---

## 📦 Smart Contract Architecture (`contracts/agentvault_keeper`)

- **`initialize(env, admin, treasury, keeper_fee_bps, reserve_bps, min_threshold)`**: Configures fee and reserve parameters.
- **`deposit_revenue(env, agent, amount, source_memo)`**: Records incoming x402 streaming fees and task payments.
- **`trigger_keeper_rebalance(env, keeper, agent)`**: Permissionless rebalance triggered by any decentralized bot when pending revenue exceeds the threshold.
- **`set_active_status(env, admin, agent, active)`**: 1-click emergency circuit breaker.

---

## 🚀 Quickstart CLI

```bash
# Install CLI
npm install -g @sorobanagents/agentvault

# Check agent vault radar status
agentvault status <AGENT_STELLAR_ADDRESS>

# Simulate 80/20 autonomous sweep & keeper bounty
agentvault simulate-rebalance <AGENT_STELLAR_ADDRESS>
```

---

## 🧪 Unit Testing
```bash
cd contracts/agentvault_keeper
cargo test
# test result: ok. 2 passed; 0 failed
```

---

## 📜 License
MIT License. Created for the global autonomous AI agent economy on Stellar Soroban.

## Live Soroban Protocol 30 Deployment (Testnet)

- **Contract ID:** `CALYWHKZSET6H2UY4BB66OWIHTXYV5NZAB5EILDOTTXT75RQYRORA2GU`
- **Explorer:** https://stellar.expert/explorer/testnet/contract/CALYWHKZSET6H2UY4BB66OWIHTXYV5NZAB5EILDOTTXT75RQYRORA2GU
- **SAC Token (Testnet XLM):** `CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC`
- **WASM SHA-256:** `690c740ce9790c2767786c5506b5c47be4c28f99d41c73b32e280e1f7f4605c7` (23.98 KB)

### Verified Live Transactions
- `initTx`: `33a87766f3f76f48d483417e6b79f7b431beac34105f484c95a40bcd9981e0c3`
- `depositRevTx`: `6efe5f7a00691e65075d6fbab4519c83f3acf01cbbc2e322f2f869d26f8cb493`
- `rebalanceTx`: `0970bd02293ffd940c1dae866b40ae15b68c68347923d1824c72353371b68b4d`
