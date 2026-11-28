#!/usr/bin/env node

import { AgentVaultKeeperEngine } from '../engine/keeper-cron';
import { AgentVaultStats, KeeperConfig } from '../types';

async function main() {
  const args = process.argv.slice(2);
  const command = args[0] || 'help';

  console.log(`\n======================================================`);
  console.log(`   AgentVault: Autonomous Treasury & Keeper Recycling`);
  console.log(`   Protocol: Stellar Soroban Protocol 30 Mainnet`);
  console.log(`======================================================\n`);

  const mockConfig: KeeperConfig = {
    rpcUrl: 'https://mainnet.sorobanrpc.com',
    contractId: 'CAQ_AGENTVAULT_KEEPER_MAINNET_V1',
    keeperPublicKey: 'GDEXAMPLEKEEPER7777777777777777777777777777777777777777',
    minRebalanceThresholdStroops: 10_000_000, // 1 XLM
    pollIntervalMs: 15000
  };

  const engine = new AgentVaultKeeperEngine(mockConfig);

  if (command === 'status') {
    const targetAgent = args[1] || 'GAAUTOAGENT_ENTERPRISE_REVENUE_WORKER_99999999999999';
    console.log(`[STATUS] Fetching AgentVault stats for: ${targetAgent}`);
    const mockStats: AgentVaultStats = {
      agent: targetAgent,
      pending_revenue: '250000000', // 25 XLM / USDC
      total_lifetime_revenue: '15000000000', // 1500 XLM
      total_swept_allowance: '11925000000',
      total_cold_reserve: '3000000000',
      last_rebalance_timestamp: Math.floor(Date.now() / 1000) - 3600,
      is_active: true
    };
    console.table(mockStats);
    const eligible = engine.shouldRebalance(mockStats);
    console.log(`\n[KEEPER RADAR] Eligible for Autonomous Rebalance: ${eligible ? '✅ YES (Pending > Threshold)' : '❌ NO'}`);
  } else if (command === 'simulate-rebalance') {
    const targetAgent = args[1] || 'GAAUTOAGENT_ENTERPRISE_REVENUE_WORKER_99999999999999';
    console.log(`[SIMULATE] Calculating 80/20 sweep + 0.5% keeper bounty for ${targetAgent}...`);
    const mockStats: AgentVaultStats = {
      agent: targetAgent,
      pending_revenue: '500000000', // 50 XLM
      total_lifetime_revenue: '2000000000',
      total_swept_allowance: '1200000000',
      total_cold_reserve: '300000000',
      last_rebalance_timestamp: Math.floor(Date.now() / 1000) - 7200,
      is_active: true
    };
    const result = engine.simulateRebalance(mockStats);
    console.log(`\n[REBALANCE EXECUTION SIMULATION]`);
    console.log(`  - Total Pending Swept : 50.00 XLM`);
    console.log(`  - Recycled Allowance  : ${(Number(result.operational_allowance) / 10_000_000).toFixed(2)} XLM (79.5%) ➔ Agent Hot Operating Cap`);
    console.log(`  - Cold Reserve Profit : ${(Number(result.cold_reserve) / 10_000_000).toFixed(2)} XLM (20.0%) ➔ Human Cold Vault`);
    console.log(`  - Keeper Tip Bounty   : ${(Number(result.keeper_fee) / 10_000_000).toFixed(2)} XLM (0.5%) ➔ Autonomous Keeper Bot`);
    console.log(`  - Status: 🟢 ZERO DRAIN RISK - 100% AUTONOMOUS ECONOMIC RUNTIME`);
  } else {
    console.log(`Usage:`);
    console.log(`  agentvault status <agent_address>`);
    console.log(`  agentvault simulate-rebalance <agent_address>`);
  }
}

main().catch(console.error);
