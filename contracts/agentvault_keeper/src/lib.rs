#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short, Address, Env, String,
};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AgentVaultStats {
    pub agent: Address,
    pub pending_revenue: i128,
    pub total_lifetime_revenue: i128,
    pub total_swept_allowance: i128,
    pub total_cold_reserve: i128,
    pub last_rebalance_timestamp: u64,
    pub is_active: bool,
}

#[contracttype]
pub enum DataKey {
    Admin,
    Treasury,
    KeeperFeeBps,          // e.g. 50 = 0.5%
    ReserveBps,            // e.g. 2000 = 20%
    MinRebalanceThreshold, // e.g. 1_000_000 (0.1 XLM/USDC in stroops)
    Vault(Address),
    TotalManagedRevenue,
    TotalKeeperFeesDistributed,
}

#[contract]
pub struct AgentVaultKeeperContract;

#[contractimpl]
impl AgentVaultKeeperContract {
    pub fn initialize(
        env: Env,
        admin: Address,
        treasury: Address,
        keeper_fee_bps: u32,
        reserve_bps: u32,
        min_rebalance_threshold: i128,
    ) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("Already initialized");
        }
        if reserve_bps + keeper_fee_bps >= 10000 {
            panic!("Invalid reserve and fee config");
        }
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::Treasury, &treasury);
        env.storage().instance().set(&DataKey::KeeperFeeBps, &keeper_fee_bps);
        env.storage().instance().set(&DataKey::ReserveBps, &reserve_bps);
        env.storage().instance().set(&DataKey::MinRebalanceThreshold, &min_rebalance_threshold);
        env.storage().instance().set(&DataKey::TotalManagedRevenue, &0i128);
        env.storage().instance().set(&DataKey::TotalKeeperFeesDistributed, &0i128);
    }

    /// Deposit earned task/query revenue for a designated agent
    pub fn deposit_revenue(
        env: Env,
        agent: Address,
        amount: i128,
        source_memo: String,
    ) -> AgentVaultStats {
        if amount <= 0 {
            panic!("Deposit amount must be positive");
        }

        let key = DataKey::Vault(agent.clone());
        let mut stats = env.storage().instance().get(&key).unwrap_or(AgentVaultStats {
            agent: agent.clone(),
            pending_revenue: 0,
            total_lifetime_revenue: 0,
            total_swept_allowance: 0,
            total_cold_reserve: 0,
            last_rebalance_timestamp: env.ledger().timestamp(),
            is_active: true,
        });

        if !stats.is_active {
            panic!("Agent vault is deactivated");
        }

        stats.pending_revenue += amount;
        stats.total_lifetime_revenue += amount;
        env.storage().instance().set(&key, &stats);

        let total_managed: i128 = env
            .storage()
            .instance()
            .get(&DataKey::TotalManagedRevenue)
            .unwrap_or(0);
        env.storage()
            .instance()
            .set(&DataKey::TotalManagedRevenue, &(total_managed + amount));

        env.events().publish(
            (symbol_short!("deposit"), agent),
            (amount, source_memo, stats.pending_revenue),
        );

        stats
    }

    /// Permissionless keeper trigger: Sweeps pending revenue into operational allowance & cold reserve
    pub fn trigger_keeper_rebalance(
        env: Env,
        keeper: Address,
        agent: Address,
    ) -> AgentVaultStats {
        keeper.require_auth();

        let key = DataKey::Vault(agent.clone());
        let mut stats: AgentVaultStats = match env.storage().instance().get(&key) {
            Some(s) => s,
            None => panic!("Agent vault not found"),
        };

        if !stats.is_active {
            panic!("Agent vault is deactivated");
        }

        let min_threshold: i128 = env
            .storage()
            .instance()
            .get(&DataKey::MinRebalanceThreshold)
            .unwrap_or(1_000_000);

        if stats.pending_revenue < min_threshold {
            panic!("Pending revenue below rebalance threshold");
        }

        let keeper_fee_bps: u32 = env
            .storage()
            .instance()
            .get(&DataKey::KeeperFeeBps)
            .unwrap_or(50);
        let reserve_bps: u32 = env
            .storage()
            .instance()
            .get(&DataKey::ReserveBps)
            .unwrap_or(2000);

        let pending = stats.pending_revenue;
        let keeper_fee = (pending * (keeper_fee_bps as i128)) / 10000;
        let cold_reserve = (pending * (reserve_bps as i128)) / 10000;
        let operational_allowance = pending - keeper_fee - cold_reserve;

        stats.pending_revenue = 0;
        stats.total_swept_allowance += operational_allowance;
        stats.total_cold_reserve += cold_reserve;
        stats.last_rebalance_timestamp = env.ledger().timestamp();
        env.storage().instance().set(&key, &stats);

        let total_fees: i128 = env
            .storage()
            .instance()
            .get(&DataKey::TotalKeeperFeesDistributed)
            .unwrap_or(0);
        env.storage().instance().set(
            &DataKey::TotalKeeperFeesDistributed,
            &(total_fees + keeper_fee),
        );

        env.events().publish(
            (symbol_short!("rebalance"), agent),
            (keeper, operational_allowance, cold_reserve, keeper_fee),
        );

        stats
    }

    /// Admin emergency circuit breaker: toggle agent vault active status
    pub fn set_active_status(env: Env, admin: Address, agent: Address, active: bool) {
        admin.require_auth();
        let stored_admin: Address = env
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .expect("Not initialized");
        if admin != stored_admin {
            panic!("Unauthorized admin");
        }

        let key = DataKey::Vault(agent.clone());
        if let Some(mut stats) = env.storage().instance().get::<DataKey, AgentVaultStats>(&key) {
            stats.is_active = active;
            env.storage().instance().set(&key, &stats);
            env.events().publish(
                (symbol_short!("status"), agent),
                active,
            );
        } else {
            panic!("Agent vault not found");
        }
    }

    /// Retrieve stats for an agent vault
    pub fn get_vault_stats(env: Env, agent: Address) -> Option<AgentVaultStats> {
        let key = DataKey::Vault(agent);
        env.storage().instance().get(&key)
    }

    /// Retrieve global metrics
    pub fn get_global_metrics(env: Env) -> (i128, i128) {
        let total_revenue: i128 = env
            .storage()
            .instance()
            .get(&DataKey::TotalManagedRevenue)
            .unwrap_or(0);
        let total_fees: i128 = env
            .storage()
            .instance()
            .get(&DataKey::TotalKeeperFeesDistributed)
            .unwrap_or(0);
        (total_revenue, total_fees)
    }
}

#[cfg(test)]
mod test;
