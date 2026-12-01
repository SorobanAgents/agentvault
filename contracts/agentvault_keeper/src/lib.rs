#![no_std]
use soroban_sdk::{
    contract, contracterror, contractevent, contractimpl, contracttype, token, Address, Env,
    String,
};

#[cfg(test)]
mod test;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum VaultError {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    InvalidConfig = 3,
    InvalidAmount = 4,
    VaultNotFound = 5,
    VaultDeactivated = 6,
    BelowRebalanceThreshold = 7,
    UnauthorizedAdmin = 8,
}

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
    Token,
    ColdReserveVault,
    KeeperFeeBps,
    ReserveBps,
    MinRebalanceThreshold,
    Vault(Address),
    TotalManagedRevenue,
    TotalKeeperFeesDistributed,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VaultRebalanceEvent {
    pub agent: Address,
    pub keeper: Address,
    pub operational_allowance: i128,
    pub cold_reserve: i128,
    pub keeper_fee: i128,
}

#[contract]
pub struct AgentVaultKeeperContract;

#[contractimpl]
impl AgentVaultKeeperContract {
    pub fn initialize(
        env: Env,
        admin: Address,
        token: Address,
        cold_reserve_vault: Address,
        keeper_fee_bps: u32,
        reserve_bps: u32,
        min_rebalance_threshold: i128,
    ) -> Result<(), VaultError> {
        if env.storage().instance().has(&DataKey::Admin) {
            return Err(VaultError::AlreadyInitialized);
        }
        if reserve_bps + keeper_fee_bps >= 10_000 {
            return Err(VaultError::InvalidConfig);
        }
        admin.require_auth();
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::Token, &token);
        env.storage()
            .instance()
            .set(&DataKey::ColdReserveVault, &cold_reserve_vault);
        env.storage()
            .instance()
            .set(&DataKey::KeeperFeeBps, &keeper_fee_bps);
        env.storage().instance().set(&DataKey::ReserveBps, &reserve_bps);
        env.storage()
            .instance()
            .set(&DataKey::MinRebalanceThreshold, &min_rebalance_threshold);
        env.storage()
            .instance()
            .set(&DataKey::TotalManagedRevenue, &0i128);
        env.storage()
            .instance()
            .set(&DataKey::TotalKeeperFeesDistributed, &0i128);
        Ok(())
    }

    /// Deposits real SAC revenue from a payer into custody for the specified agent.
    pub fn deposit_revenue(
        env: Env,
        payer: Address,
        agent: Address,
        amount: i128,
        _source_memo: String,
    ) -> Result<AgentVaultStats, VaultError> {
        payer.require_auth();
        if amount <= 0 {
            return Err(VaultError::InvalidAmount);
        }
        let token_addr: Address = env
            .storage()
            .instance()
            .get(&DataKey::Token)
            .ok_or(VaultError::NotInitialized)?;

        let mut stats = env
            .storage()
            .persistent()
            .get(&DataKey::Vault(agent.clone()))
            .unwrap_or(AgentVaultStats {
                agent: agent.clone(),
                pending_revenue: 0,
                total_lifetime_revenue: 0,
                total_swept_allowance: 0,
                total_cold_reserve: 0,
                last_rebalance_timestamp: env.ledger().timestamp(),
                is_active: true,
            });

        if !stats.is_active {
            return Err(VaultError::VaultDeactivated);
        }

        token::Client::new(&env, &token_addr).transfer(
            &payer,
            &env.current_contract_address(),
            &amount,
        );

        stats.pending_revenue += amount;
        stats.total_lifetime_revenue += amount;
        env.storage()
            .persistent()
            .set(&DataKey::Vault(agent), &stats);

        let total_managed: i128 = env
            .storage()
            .instance()
            .get(&DataKey::TotalManagedRevenue)
            .unwrap_or(0);
        env.storage()
            .instance()
            .set(&DataKey::TotalManagedRevenue, &(total_managed + amount));

        Ok(stats)
    }

    /// Permissionless keeper trigger: atomically executes 3-way SAC settlement (operational -> agent, reserve -> cold vault, tip -> keeper).
    pub fn trigger_keeper_rebalance(
        env: Env,
        keeper: Address,
        agent: Address,
    ) -> Result<AgentVaultStats, VaultError> {
        keeper.require_auth();

        let token_addr: Address = env
            .storage()
            .instance()
            .get(&DataKey::Token)
            .ok_or(VaultError::NotInitialized)?;
        let cold_vault: Address = env
            .storage()
            .instance()
            .get(&DataKey::ColdReserveVault)
            .ok_or(VaultError::NotInitialized)?;

        let mut stats: AgentVaultStats = env
            .storage()
            .persistent()
            .get(&DataKey::Vault(agent.clone()))
            .ok_or(VaultError::VaultNotFound)?;

        if !stats.is_active {
            return Err(VaultError::VaultDeactivated);
        }

        let min_threshold: i128 = env
            .storage()
            .instance()
            .get(&DataKey::MinRebalanceThreshold)
            .unwrap_or(1_000_000);
        if stats.pending_revenue < min_threshold {
            return Err(VaultError::BelowRebalanceThreshold);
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
        let keeper_fee = (pending * (keeper_fee_bps as i128)) / 10_000;
        let cold_reserve = (pending * (reserve_bps as i128)) / 10_000;
        let operational_allowance = pending - keeper_fee - cold_reserve;

        stats.pending_revenue = 0;
        stats.total_swept_allowance += operational_allowance;
        stats.total_cold_reserve += cold_reserve;
        stats.last_rebalance_timestamp = env.ledger().timestamp();
        env.storage()
            .persistent()
            .set(&DataKey::Vault(agent.clone()), &stats);

        let total_fees: i128 = env
            .storage()
            .instance()
            .get(&DataKey::TotalKeeperFeesDistributed)
            .unwrap_or(0);
        env.storage().instance().set(
            &DataKey::TotalKeeperFeesDistributed,
            &(total_fees + keeper_fee),
        );

        let token_client = token::Client::new(&env, &token_addr);
        let vault_addr = env.current_contract_address();
        if operational_allowance > 0 {
            token_client.transfer(&vault_addr, &agent, &operational_allowance);
        }
        if cold_reserve > 0 {
            token_client.transfer(&vault_addr, &cold_vault, &cold_reserve);
        }
        if keeper_fee > 0 {
            token_client.transfer(&vault_addr, &keeper, &keeper_fee);
        }

        VaultRebalanceEvent {
            agent,
            keeper,
            operational_allowance,
            cold_reserve,
            keeper_fee,
        }
        .publish(&env);

        Ok(stats)
    }

    pub fn set_active_status(
        env: Env,
        admin: Address,
        agent: Address,
        active: bool,
    ) -> Result<(), VaultError> {
        admin.require_auth();
        let stored_admin: Address = env
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .ok_or(VaultError::NotInitialized)?;
        if admin != stored_admin {
            return Err(VaultError::UnauthorizedAdmin);
        }

        let mut stats: AgentVaultStats = env
            .storage()
            .persistent()
            .get(&DataKey::Vault(agent.clone()))
            .ok_or(VaultError::VaultNotFound)?;
        stats.is_active = active;
        env.storage()
            .persistent()
            .set(&DataKey::Vault(agent), &stats);
        Ok(())
    }

    pub fn get_vault_stats(env: Env, agent: Address) -> Option<AgentVaultStats> {
        env.storage().persistent().get(&DataKey::Vault(agent))
    }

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
