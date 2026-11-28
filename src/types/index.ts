export interface AgentVaultStats {
  agent: string;
  pending_revenue: string; // in stroops or units
  total_lifetime_revenue: string;
  total_swept_allowance: string;
  total_cold_reserve: string;
  last_rebalance_timestamp: number;
  is_active: boolean;
}

export interface RebalanceResult {
  agent: string;
  keeper: string;
  operational_allowance: string;
  cold_reserve: string;
  keeper_fee: string;
  tx_hash: string;
  timestamp: number;
}

export interface KeeperConfig {
  rpcUrl: string;
  contractId: string;
  keeperSecretKey?: string;
  keeperPublicKey: string;
  minRebalanceThresholdStroops: number;
  pollIntervalMs: number;
}
