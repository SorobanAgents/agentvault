#![cfg(test)]

use super::*;
use soroban_sdk::{
    testutils::{Address as _, Ledger},
    Address, Env, String,
};

#[test]
fn test_vault_lifecycle_and_keeper_rebalance() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register(AgentVaultKeeperContract, ());
    let client = AgentVaultKeeperContractClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    let treasury = Address::generate(&env);
    let agent = Address::generate(&env);
    let keeper = Address::generate(&env);

    // Initialize with 50 bps keeper fee (0.5%), 2000 bps reserve (20%), 10_000_000 threshold (1 XLM)
    client.initialize(&admin, &treasury, &50u32, &2000u32, &10_000_000i128);

    // Deposit 100 XLM (1_000_000_000 stroops)
    let deposit_amount = 1_000_000_000i128;
    let memo = String::from_str(&env, "x402_api_query_batch_revenue");
    let stats = client.deposit_revenue(&agent, &deposit_amount, &memo);

    assert_eq!(stats.pending_revenue, deposit_amount);
    assert_eq!(stats.total_lifetime_revenue, deposit_amount);
    assert_eq!(stats.is_active, true);

    // Trigger keeper rebalance
    let rebalanced = client.trigger_keeper_rebalance(&keeper, &agent);

    // Calculations:
    // pending = 1_000_000_000
    // keeper_fee = 1_000_000_000 * 50 / 10000 = 5_000_000 (0.5 XLM)
    // cold_reserve = 1_000_000_000 * 2000 / 10000 = 200_000_000 (20 XLM)
    // operational_allowance = 1_000_000_000 - 5_000_000 - 200_000_000 = 795_000_000 (79.5 XLM)
    assert_eq!(rebalanced.pending_revenue, 0);
    assert_eq!(rebalanced.total_cold_reserve, 200_000_000i128);
    assert_eq!(rebalanced.total_swept_allowance, 795_000_000i128);

    // Check global metrics
    let (total_revenue, total_fees) = client.get_global_metrics();
    assert_eq!(total_revenue, 1_000_000_000i128);
    assert_eq!(total_fees, 5_000_000i128);

    // Query vault stats
    let query_stats = client.get_vault_stats(&agent).unwrap();
    assert_eq!(query_stats.total_lifetime_revenue, 1_000_000_000i128);
    assert_eq!(query_stats.total_cold_reserve, 200_000_000i128);
}

#[test]
fn test_circuit_breaker_deactivation() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register(AgentVaultKeeperContract, ());
    let client = AgentVaultKeeperContractClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    let treasury = Address::generate(&env);
    let agent = Address::generate(&env);

    client.initialize(&admin, &treasury, &50u32, &2000u32, &10_000_000i128);

    let deposit_amount = 50_000_000i128;
    let memo = String::from_str(&env, "initial_deposit");
    client.deposit_revenue(&agent, &deposit_amount, &memo);

    // Admin trips circuit breaker
    client.set_active_status(&admin, &agent, &false);

    let stats = client.get_vault_stats(&agent).unwrap();
    assert_eq!(stats.is_active, false);
}
