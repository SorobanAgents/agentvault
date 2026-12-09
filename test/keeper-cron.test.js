const { describe, it } = require("node:test");
const assert = require("node:assert/strict");
const { AgentVaultKeeperEngine } = require("../dist/engine/keeper-cron");

const BASE_CONFIG = {
  keeperPublicKey: "GKEEPERAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
  minRebalanceThresholdStroops: "10000000", // 1 XLM
};

function makeStats(overrides = {}) {
  return {
    agent: "GAGENTAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
    pending_revenue: "10000000",
    is_active: true,
    ...overrides,
  };
}

describe("AgentVaultKeeperEngine", () => {
  it("skips rebalance when vault is inactive even if revenue exceeds threshold", () => {
    const engine = new AgentVaultKeeperEngine(BASE_CONFIG);
    assert.equal(
      engine.shouldRebalance(makeStats({ is_active: false, pending_revenue: "999999999" })),
      false
    );
  });

  it("skips rebalance when pending_revenue is strictly below minRebalanceThresholdStroops", () => {
    const engine = new AgentVaultKeeperEngine(BASE_CONFIG);
    assert.equal(
      engine.shouldRebalance(makeStats({ pending_revenue: "9999999" })),
      false
    );
  });

  it("triggers rebalance at exact threshold and above threshold", () => {
    const engine = new AgentVaultKeeperEngine(BASE_CONFIG);
    assert.equal(engine.shouldRebalance(makeStats({ pending_revenue: "10000000" })), true);
    assert.equal(engine.shouldRebalance(makeStats({ pending_revenue: "500000000000" })), true);
  });

  it("computes default 50 bps keeper fee, 2000 bps cold reserve, and 7950 bps operational allowance", () => {
    const engine = new AgentVaultKeeperEngine(BASE_CONFIG);
    const res = engine.simulateRebalance(makeStats({ pending_revenue: "100000000" }));
    assert.equal(res.keeper_fee, "500000");
    assert.equal(res.cold_reserve, "20000000");
    assert.equal(res.operational_allowance, "79500000");
    assert.equal(res.keeper, BASE_CONFIG.keeperPublicKey);
    assert.equal(res.agent, "GAGENTAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA");
    assert.ok(res.tx_hash.startsWith("0x_sim_"));
  });

  it("preserves exact stroop conservation under custom BPS splits and integer floor rounding", () => {
    const engine = new AgentVaultKeeperEngine(BASE_CONFIG);
    const pending = "12345678901234567";
    const res = engine.simulateRebalance(makeStats({ pending_revenue: pending }), 75, 1500);
    const sum =
      BigInt(res.keeper_fee) +
      BigInt(res.cold_reserve) +
      BigInt(res.operational_allowance);
    assert.equal(sum, BigInt(pending));
  });
});
