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

#[test]
fn test_odd_amount_bps_rounding_conserves_exact_stroops() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let payer = Address::generate(&env);
    let agent = Address::generate(&env);
    let keeper = Address::generate(&env);
    let cold_vault = Address::generate(&env);

    let sac = env.register_stellar_asset_contract_v2(admin.clone());
    StellarAssetClient::new(&env, &sac.address()).mint(&payer, &500_000_000);
    let token_client = token::Client::new(&env, &sac.address());

    let contract_id = env.register(AgentVaultKeeperContract, ());
    let client = AgentVaultKeeperContractClient::new(&env, &contract_id);
    // Odd BPS: 0.37% keeper (37 bps), 13.33% cold reserve (1333 bps)
    let keeper_bps: u32 = 37;
    let reserve_bps: u32 = 1333;
    client.initialize(&admin, &sac.address(), &cold_vault, &keeper_bps, &reserve_bps, &1i128);

    let odd_amounts = [1_000_003i128, 1_000_007i128, 13_333_337i128, 99_999_999i128];
    let mut expected_agent: i128 = 0;
    let mut expected_cold: i128 = 0;
    let mut expected_keeper: i128 = 0;
    let mut expected_total: i128 = 0;

    for amt in odd_amounts {
        client.deposit_revenue(&payer, &agent, &amt, &String::from_str(&env, "odd-rev"));
        let stats = client.trigger_keeper_rebalance(&keeper, &agent);
        assert_eq!(stats.pending_revenue, 0);

        let k_fee = (amt * (keeper_bps as i128)) / 10_000;
        let c_res = (amt * (reserve_bps as i128)) / 10_000;
        let op_allow = amt - k_fee - c_res;
        // Exact stroop conservation invariant
        assert_eq!(op_allow + c_res + k_fee, amt);

        expected_agent += op_allow;
        expected_cold += c_res;
        expected_keeper += k_fee;
        expected_total += amt;

        assert_eq!(token_client.balance(&agent), expected_agent);
        assert_eq!(token_client.balance(&cold_vault), expected_cold);
        assert_eq!(token_client.balance(&keeper), expected_keeper);
        assert_eq!(token_client.balance(&contract_id), 0);
        assert_eq!(stats.total_swept_allowance, expected_agent);
        assert_eq!(stats.total_cold_reserve, expected_cold);
        assert_eq!(stats.total_lifetime_revenue, expected_total);
    }

    let (total_rev, total_fees) = client.get_global_metrics();
    assert_eq!(total_rev, expected_total);
    assert_eq!(total_fees, expected_keeper);
    assert_eq!(expected_agent + expected_cold + expected_keeper, expected_total);
}

#[test]
#[should_panic(expected = "Error(Contract, #7)")]
fn test_rebalance_below_threshold_panics() {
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
    client.initialize(&admin, &sac.address(), &cold_vault, &100u32, &2000u32, &10_000_000i128);

    // 1 stroop below min_rebalance_threshold
    client.deposit_revenue(&payer, &agent, &9_999_999, &String::from_str(&env, "below"));
    client.trigger_keeper_rebalance(&keeper, &agent);
}

#[test]
fn test_rebalance_at_exact_threshold_and_zero_fee_dust_conserves_stroops() {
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
    // Threshold = 101 stroops; keeper_fee_bps = 50 -> floor(101 * 50 / 10000) = 0 keeper fee
    client.initialize(&admin, &sac.address(), &cold_vault, &50u32, &2000u32, &101i128);

    client.deposit_revenue(&payer, &agent, &101, &String::from_str(&env, "exact-threshold"));
    let stats = client.trigger_keeper_rebalance(&keeper, &agent);
    assert_eq!(stats.pending_revenue, 0);
    // keeper_fee = 0, cold_reserve = 20, operational = 81 -> 0 + 20 + 81 == 101
    assert_eq!(token_client.balance(&keeper), 0);
    assert_eq!(token_client.balance(&cold_vault), 20);
    assert_eq!(token_client.balance(&agent), 81);
    assert_eq!(token_client.balance(&contract_id), 0);
}
