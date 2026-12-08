const assert = require('assert');
const { Keypair, xdr } = require('@stellar/stellar-sdk');
const {
  fetchLiveVaultStats,
  buildRebalanceOperation,
  runAgentVaultCli
} = require('../dist/cli/agentvault-cli.js');
const { SorobanModuleClient, SOROBAN_TESTNET_DEPLOYMENT } = require('../dist/soroban-adapter.js');

async function runTests() {
  console.log('--- Testing AgentVault CLI SorobanModuleClient Integration ---');
  const agentPub = Keypair.random().publicKey();
  const keeperPub = Keypair.random().publicKey();

  // Test 1: fetchLiveVaultStats calls simulateRead('get_vault_stats', address(agent))
  let readCalls = 0;
  const mockClient = {
    async simulateRead(caller, method, ...args) {
      readCalls++;
      assert.strictEqual(caller, agentPub);
      assert.strictEqual(method, 'get_vault_stats');
      assert.strictEqual(args.length, 1);
      return {
        agent: agentPub,
        pending_revenue: '25000000',
        total_lifetime_revenue: '100000000',
        total_swept_allowance: '60000000',
        total_cold_reserve: '15000000',
        last_rebalance_timestamp: 1750000000,
        is_active: true
      };
    },
    buildCallOperation(method, ...args) {
      return new SorobanModuleClient().buildCallOperation(method, ...args);
    }
  };

  const stats = await fetchLiveVaultStats(agentPub, mockClient);
  assert.strictEqual(readCalls, 1);
  assert.strictEqual(stats.agent, agentPub);
  assert.strictEqual(stats.pending_revenue, '25000000');
  console.log('  ✓ Test 1 Passed: fetchLiveVaultStats queries get_vault_stats via SorobanModuleClient');

  // Test 2: buildRebalanceOperation builds valid Soroban XDR operation for trigger_keeper_rebalance
  const built = buildRebalanceOperation(keeperPub, agentPub, new SorobanModuleClient());
  assert.strictEqual(built.method, 'trigger_keeper_rebalance');
  assert.strictEqual(built.contractId, SOROBAN_TESTNET_DEPLOYMENT.contractId);
  assert.strictEqual(built.keeper, keeperPub);
  assert.strictEqual(built.agent, agentPub);
  const parsedOp = xdr.Operation.fromXDR(built.operationXdr, 'base64');
  assert.strictEqual(parsedOp.body().switch().name, 'invokeHostFunction');
  console.log('  ✓ Test 2 Passed: buildRebalanceOperation produces valid base64 InvokeHostFunction XDR');

  // Test 3: CLI `stats` subcommand executes end-to-end with mock client
  await runAgentVaultCli(['stats', agentPub], mockClient);
  assert.strictEqual(readCalls, 2);
  console.log('  ✓ Test 3 Passed: CLI stats subcommand runs cleanly');

  // Test 4: CLI `rebalance-op` subcommand executes end-to-end
  await runAgentVaultCli(['rebalance-op', keeperPub, agentPub], new SorobanModuleClient());
  console.log('  ✓ Test 4 Passed: CLI rebalance-op subcommand runs cleanly');

  // Test 5: Missing args throw clear usage error
  await assert.rejects(() => runAgentVaultCli(['stats'], mockClient), /Usage: agentvault stats/);
  await assert.rejects(() => runAgentVaultCli(['rebalance-op', keeperPub], mockClient), /Usage: agentvault rebalance-op/);
  console.log('  ✓ Test 5 Passed: Missing CLI arguments rejected with usage error');

  console.log('\n🎉 ALL 5 AGENTVAULT CLI SOROBAN TESTS PASSED!\n');
}

runTests().catch(err => {
  console.error('Test Failed:', err);
  process.exit(1);
});
