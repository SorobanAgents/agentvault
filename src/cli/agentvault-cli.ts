#!/usr/bin/env node

import { AgentVaultKeeperEngine } from '../engine/keeper-cron';
import { SorobanModuleClient, SOROBAN_TESTNET_DEPLOYMENT } from '../soroban-adapter';
import { AgentVaultStats, KeeperConfig } from '../types';

export interface VaultSorobanClientLike {
  simulateRead<T = unknown>(callerPublicKey: string, method: string, ...args: any[]): Promise<T>;
  buildCallOperation(method: string, ...args: any[]): { toXDR(format: 'base64'): string };
}

export async function fetchLiveVaultStats(
  agentPubkey: string,
  client: VaultSorobanClientLike = new SorobanModuleClient(),
  callerPubkey: string = agentPubkey
): Promise<AgentVaultStats | null> {
  const result = await client.simulateRead<AgentVaultStats | null | undefined>(
    callerPubkey,
    'get_vault_stats',
    SorobanModuleClient.address(agentPubkey)
  );
  return result ?? null;
}

export function buildRebalanceOperation(
  keeperPubkey: string,
  agentPubkey: string,
  client: VaultSorobanClientLike = new SorobanModuleClient()
): { method: string; contractId: string; keeper: string; agent: string; operationXdr: string } {
  const op = client.buildCallOperation(
    'trigger_keeper_rebalance',
    SorobanModuleClient.address(keeperPubkey),
    SorobanModuleClient.address(agentPubkey)
  );
  return {
    method: 'trigger_keeper_rebalance',
    contractId: SOROBAN_TESTNET_DEPLOYMENT.contractId,
    keeper: keeperPubkey,
    agent: agentPubkey,
    operationXdr: op.toXDR('base64'),
  };
}

export async function runAgentVaultCli(
  args: string[],
  client: VaultSorobanClientLike = new SorobanModuleClient()
): Promise<void> {
  const command = args[0] || 'help';

  const keeperConfig: KeeperConfig = {
    rpcUrl: SOROBAN_TESTNET_DEPLOYMENT.rpcUrl,
    contractId: SOROBAN_TESTNET_DEPLOYMENT.contractId,
    keeperPublicKey: args[1] || 'GDEXAMPLEKEEPER7777777777777777777777777777777777777777',
    minRebalanceThresholdStroops: 10_000_000, // 1 XLM
    pollIntervalMs: 15000
  };
  const engine = new AgentVaultKeeperEngine(keeperConfig);

  if (command === 'stats') {
    const agentPubkey = args[1];
    if (!agentPubkey) {
      throw new Error('Usage: agentvault stats <agentPubkey> [callerPubkey]');
    }
    const callerPubkey = args[2] || agentPubkey;
    const stats = await fetchLiveVaultStats(agentPubkey, client, callerPubkey);
    if (!stats) {
      console.log(`[STATS] No on-chain vault found for ${agentPubkey}`);
      return;
    }
    console.log(`[STATS] Live Soroban Vault Stats (${SOROBAN_TESTNET_DEPLOYMENT.contractId}):`);
    console.log(JSON.stringify(stats, (_k, v) => (typeof v === 'bigint' ? v.toString() : v), 2));
    const normalized: AgentVaultStats = {
      ...stats,
      pending_revenue: String(stats.pending_revenue),
      total_lifetime_revenue: String(stats.total_lifetime_revenue),
      total_swept_allowance: String(stats.total_swept_allowance),
      total_cold_reserve: String(stats.total_cold_reserve),
    };
    const eligible = engine.shouldRebalance(normalized);
    console.log(`[KEEPER RADAR] Eligible for trigger_keeper_rebalance: ${eligible ? 'YES' : 'NO'}`);
    return;
  }

  if (command === 'rebalance-op') {
    const keeperPubkey = args[1];
    const agentPubkey = args[2];
    if (!keeperPubkey || !agentPubkey) {
      throw new Error('Usage: agentvault rebalance-op <keeperPubkey> <agentPubkey>');
    }
    const built = buildRebalanceOperation(keeperPubkey, agentPubkey, client);
    console.log(JSON.stringify(built, null, 2));
    return;
  }

  if (command === 'status') {
    const targetAgent = args[1] || 'GAAUTOAGENT_ENTERPRISE_REVENUE_WORKER_99999999999999';
    console.log(`[STATUS] Fetching AgentVault stats for: ${targetAgent}`);
    const mockStats: AgentVaultStats = {
      agent: targetAgent,
      pending_revenue: '250000000',
      total_lifetime_revenue: '15000000000',
      total_swept_allowance: '11925000000',
      total_cold_reserve: '3000000000',
      last_rebalance_timestamp: Math.floor(Date.now() / 1000) - 3600,
      is_active: true
    };
    console.table(mockStats);
    const eligible = engine.shouldRebalance(mockStats);
    console.log(`\n[KEEPER RADAR] Eligible for Autonomous Rebalance: ${eligible ? '✅ YES (Pending > Threshold)' : '❌ NO'}`);
    return;
  }

  if (command === 'simulate-rebalance') {
    const targetAgent = args[1] || 'GAAUTOAGENT_ENTERPRISE_REVENUE_WORKER_99999999999999';
    console.log(`[SIMULATE] Calculating 80/20 sweep + 0.5% keeper bounty for ${targetAgent}...`);
    const mockStats: AgentVaultStats = {
      agent: targetAgent,
      pending_revenue: '500000000',
      total_lifetime_revenue: '2000000000',
      total_swept_allowance: '1200000000',
      total_cold_reserve: '300000000',
      last_rebalance_timestamp: Math.floor(Date.now() / 1000) - 7200,
      is_active: true
    };
    const result = engine.simulateRebalance(mockStats);
    console.log(`\n[REBALANCE EXECUTION SIMULATION]`);
    console.log(`  - Recycled Allowance  : ${(Number(result.operational_allowance) / 10_000_000).toFixed(2)} XLM`);
    console.log(`  - Cold Reserve Profit : ${(Number(result.cold_reserve) / 10_000_000).toFixed(2)} XLM`);
    console.log(`  - Keeper Tip Bounty   : ${(Number(result.keeper_fee) / 10_000_000).toFixed(2)} XLM`);
    return;
  }

  console.log(`Usage:`);
  console.log(`  agentvault stats <agentPubkey> [callerPubkey]`);
  console.log(`  agentvault rebalance-op <keeperPubkey> <agentPubkey>`);
  console.log(`  agentvault status <agent_address>`);
  console.log(`  agentvault simulate-rebalance <agent_address>`);
}

if (require.main === module) {
  runAgentVaultCli(process.argv.slice(2)).catch((err) => {
    console.error(err);
    process.exit(1);
  });
}
