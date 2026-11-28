import { AgentVaultStats, RebalanceResult, KeeperConfig } from '../types';

export class AgentVaultKeeperEngine {
  private config: KeeperConfig;

  constructor(config: KeeperConfig) {
    this.config = config;
  }

  /**
   * Evaluates whether an agent's vault meets the threshold for autonomous rebalancing
   */
  public shouldRebalance(stats: AgentVaultStats): boolean {
    if (!stats.is_active) return false;
    const pending = BigInt(stats.pending_revenue);
    return pending >= BigInt(this.config.minRebalanceThresholdStroops);
  }

  /**
   * Simulates a keeper rebalance locally before on-chain dispatch
   */
  public simulateRebalance(
    stats: AgentVaultStats,
    keeperFeeBps: number = 50,
    reserveBps: number = 2000
  ): RebalanceResult {
    const pending = BigInt(stats.pending_revenue);
    const keeperFee = (pending * BigInt(keeperFeeBps)) / 10000n;
    const coldReserve = (pending * BigInt(reserveBps)) / 10000n;
    const operationalAllowance = pending - keeperFee - coldReserve;

    return {
      agent: stats.agent,
      keeper: this.config.keeperPublicKey,
      operational_allowance: operationalAllowance.toString(),
      cold_reserve: coldReserve.toString(),
      keeper_fee: keeperFee.toString(),
      tx_hash: `0x_sim_${Date.now().toString(16)}`,
      timestamp: Date.now()
    };
  }
}
