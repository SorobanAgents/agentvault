#![cfg(test)]

use super::*;
use soroban_sdk::{
    testutils::Address as _,
    token::StellarAssetClient,
    Env, String,
};

#[test]
fn test_sac_agentvault_deposit_and_three_way_keeper_rebalance() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let payer = Address::generate(&env);
    let agent = Address::generate(&env);
    let keeper = Address::generate(&env);
    let cold_vault = Address::generate(&env);

    let sac = env.register_stellar_asset_contract_v2(admin.clone());
    StellarAssetClient::new(&env, &sac.address()).mint(&payer, &50_000_000);
    let token_client = token::Client::new(&env, &sac.address());

    let contract_id = env.register(AgentVaultKeeperContract, ());
    let client = AgentVaultKeeperContractClient::new(&env, &contract_id);
    // 1% keeper fee (100 bps), 20% cold reserve (2000 bps), min threshold 1 XLM (10_000_000)
    client.initialize(
        &admin,
        &sac.address(),
        &cold_vault,
        &100u32,
        &2000u32,
        &10_000_000i128,
    );

    client.deposit_revenue(
        &payer,
        &agent,
        &20_000_000,
        &String::from_str(&env, "x402-query-batch"),
    );
    assert_eq!(token_client.balance(&contract_id), 20_000_000);

    let stats = client.trigger_keeper_rebalance(&keeper, &agent);
    assert_eq!(stats.pending_revenue, 0);
    // 1% of 20M = 200k keeper; 20% of 20M = 4M cold reserve; 15.8M operational agent
    assert_eq!(token_client.balance(&keeper), 200_000);
    assert_eq!(token_client.balance(&cold_vault), 4_000_000);
    assert_eq!(token_client.balance(&agent), 15_800_000);
    assert_eq!(token_client.balance(&contract_id), 0);

    let (total_rev, total_fees) = client.get_global_metrics();
    assert_eq!(total_rev, 20_000_000);
    assert_eq!(total_fees, 200_000);
}

#[test]
#[should_panic(expected = "Error(Contract, #6)")]
fn test_circuit_breaker_blocks_deposit_and_rebalance() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let payer = Address::generate(&env);
    let agent = Address::generate(&env);
    let keeper = Address::generate(&env);
    let cold_vault = Address::generate(&env);

    let sac = env.register_stellar_asset_contract_v2(admin.clone());
    StellarAssetClient::new(&env, &sac.address()).mint(&payer, &50_000_000);

    let contract_id = env.register(AgentVaultKeeperContract, ());
    let client = AgentVaultKeeperContractClient::new(&env, &contract_id);
    client.initialize(&admin, &sac.address(), &cold_vault, &50u32, &2000u32, &1_000_000);

    client.deposit_revenue(&payer, &agent, &10_000_000, &String::from_str(&env, "rev"));
    client.set_active_status(&admin, &agent, &false);
    client.trigger_keeper_rebalance(&keeper, &agent);
}
