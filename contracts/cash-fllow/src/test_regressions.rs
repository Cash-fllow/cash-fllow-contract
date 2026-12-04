#[cfg(test)]
extern crate std;

use soroban_sdk::{
    testutils::{Address as _, Ledger as _},
    Address, Env,
};

use crate::errors::ContractError;
use crate::{Contract, ContractClient, EscrowStatus, APPEAL_WINDOW_LEDGERS};

fn setup<'a>() -> (Env, ContractClient<'a>) {
    let env = Env::default();
    let contract_id = env.register(Contract, ());
    let client = ContractClient::new(&env, &contract_id);
    (env, client)
}

#[test]
fn regression_fee_calculation_applies_min_cap_then_amount_cap() {
    let (env, client) = setup();
    let admin = Address::generate(&env);
    let buyer = Address::generate(&env);
    let seller = Address::generate(&env);
    let collector = Address::generate(&env);

    let token_id = env.register_stellar_asset_contract_v2(admin.clone());
    let token_admin = soroban_sdk::token::StellarAssetClient::new(&env, &token_id.address());
    let token = soroban_sdk::token::Client::new(&env, &token_id.address());

    env.mock_all_auths();
    // 1% fee, min fee larger than amount, max 0 (no cap). Fee must clamp to amount.
    client.initialize(&admin, &collector, &100, &500, &0);
    token_admin.mint(&buyer, &100);

    let escrow_id = client.create_escrow(
        &buyer,
        &seller,
        &token_id.address(),
        &100,
        &None,
        &None,
        &None,
        &None,
    );
    client.fund_escrow(&escrow_id);
    client.release_escrow(&escrow_id);

    assert_eq!(token.balance(&seller), 0);
    assert_eq!(client.get_pending_fee(&collector, &token_id.address()), 100);
    assert_eq!(client.get_total_fees_collected(), 100);
}

#[test]
fn regression_fee_calculation_applies_max_cap_after_percentage() {
    let (env, client) = setup();
    let admin = Address::generate(&env);
    let buyer = Address::generate(&env);
    let seller = Address::generate(&env);
    let collector = Address::generate(&env);

    let token_id = env.register_stellar_asset_contract_v2(admin.clone());
    let token_admin = soroban_sdk::token::StellarAssetClient::new(&env, &token_id.address());
    let token = soroban_sdk::token::Client::new(&env, &token_id.address());

    env.mock_all_auths();
    // 10% fee would be 1_000, but max cap is 150.
    client.initialize(&admin, &collector, &1000, &0, &150);
    token_admin.mint(&buyer, &10_000);

    let escrow_id = client.create_escrow(
        &buyer,
        &seller,
        &token_id.address(),
        &10_000,
        &None,
        &None,
        &None,
        &None,
    );
    client.fund_escrow(&escrow_id);
    client.release_escrow(&escrow_id);

    assert_eq!(token.balance(&seller), 9_850);
    assert_eq!(client.get_pending_fee(&collector, &token_id.address()), 150);
}

#[test]
fn regression_fee_not_charged_on_refund_resolution() {
    let (env, client) = setup();
    let admin = Address::generate(&env);
    let buyer = Address::generate(&env);
    let seller = Address::generate(&env);
    let arbiter = Address::generate(&env);
    let collector = Address::generate(&env);

    let token_id = env.register_stellar_asset_contract_v2(admin.clone());
    let token_admin = soroban_sdk::token::StellarAssetClient::new(&env, &token_id.address());
    let token = soroban_sdk::token::Client::new(&env, &token_id.address());

    env.mock_all_auths();
    client.initialize(&admin, &collector, &500, &0, &0); // 5% fee
    token_admin.mint(&buyer, &1_000);

    let escrow_id = client.create_escrow(
        &buyer,
        &seller,
        &token_id.address(),
        &1_000,
        &None,
        &Some(arbiter.clone()),
        &None,
        &None,
    );
    client.fund_escrow(&escrow_id);

    env.as_contract(&client.address, || {
        let mut escrow: crate::types::Escrow = env
            .storage()
            .persistent()
            .get(&crate::types::DataKey::Escrow(escrow_id))
            .unwrap();
        escrow.status = EscrowStatus::Disputed;
        env.storage()
            .persistent()
            .set(&crate::types::DataKey::Escrow(escrow_id), &escrow);
    });

    client.resolve_dispute(&escrow_id, &1u32); // refund buyer
    env.ledger()
        .with_mut(|l| l.sequence_number += APPEAL_WINDOW_LEDGERS + 1);
    client.claim_disputed_funds(&escrow_id);

    assert_eq!(token.balance(&buyer), 1_000);
    assert_eq!(token.balance(&seller), 0);
    assert_eq!(client.get_pending_fee(&collector, &token_id.address()), 0);
}

#[test]
fn regression_dispute_resolution_rejects_invalid_resolution_code() {
    let (env, client) = setup();
    let admin = Address::generate(&env);
    let buyer = Address::generate(&env);
    let seller = Address::generate(&env);
    let arbiter = Address::generate(&env);

    let token_id = env.register_stellar_asset_contract_v2(admin.clone());
    let token_admin = soroban_sdk::token::StellarAssetClient::new(&env, &token_id.address());

    env.mock_all_auths();
    client.initialize(&admin, &admin, &0, &0, &0);
    token_admin.mint(&buyer, &1_000);

    let escrow_id = client.create_escrow(
        &buyer,
        &seller,
        &token_id.address(),
        &1_000,
        &None,
        &Some(arbiter.clone()),
        &None,
        &None,
    );
    client.fund_escrow(&escrow_id);

    env.as_contract(&client.address, || {
        let mut escrow: crate::types::Escrow = env
            .storage()
            .persistent()
            .get(&crate::types::DataKey::Escrow(escrow_id))
            .unwrap();
        escrow.status = EscrowStatus::Disputed;
        env.storage()
            .persistent()
            .set(&crate::types::DataKey::Escrow(escrow_id), &escrow);
    });

    let result = client.try_resolve_dispute(&escrow_id, &2u32);
    assert_eq!(result, Err(Ok(ContractError::InvalidEscrowState)));
}

#[test]
fn regression_claim_disputed_funds_blocked_before_appeal_window_closes() {
    let (env, client) = setup();
    let admin = Address::generate(&env);
    let buyer = Address::generate(&env);
    let seller = Address::generate(&env);
    let arbiter = Address::generate(&env);

    let token_id = env.register_stellar_asset_contract_v2(admin.clone());
    let token_admin = soroban_sdk::token::StellarAssetClient::new(&env, &token_id.address());

    env.mock_all_auths();
    client.initialize(&admin, &admin, &0, &0, &0);
    token_admin.mint(&buyer, &1_000);

    let escrow_id = client.create_escrow(
        &buyer,
        &seller,
        &token_id.address(),
        &1_000,
        &None,
        &Some(arbiter),
        &None,
        &None,
    );
    client.fund_escrow(&escrow_id);

    env.as_contract(&client.address, || {
        let mut escrow: crate::types::Escrow = env
            .storage()
            .persistent()
            .get(&crate::types::DataKey::Escrow(escrow_id))
            .unwrap();
        escrow.status = EscrowStatus::Disputed;
        env.storage()
            .persistent()
            .set(&crate::types::DataKey::Escrow(escrow_id), &escrow);
    });

    client.resolve_dispute(&escrow_id, &0u32); // release to seller
                                               // No ledger advance.
    let result = client.try_claim_disputed_funds(&escrow_id);
    assert_eq!(result, Err(Ok(ContractError::AppealWindowNotClosed)));
}

#[test]
fn regression_dispute_release_path_charges_fee_and_records_totals() {
    let (env, client) = setup();
    let admin = Address::generate(&env);
    let buyer = Address::generate(&env);
    let seller = Address::generate(&env);
    let arbiter = Address::generate(&env);
    let collector = Address::generate(&env);

    let token_id = env.register_stellar_asset_contract_v2(admin.clone());
    let token_admin = soroban_sdk::token::StellarAssetClient::new(&env, &token_id.address());
    let token = soroban_sdk::token::Client::new(&env, &token_id.address());

    env.mock_all_auths();
    client.initialize(&admin, &collector, &250, &0, &0); // 2.5%
    token_admin.mint(&buyer, &2_000);

    let escrow_id = client.create_escrow(
        &buyer,
        &seller,
        &token_id.address(),
        &2_000,
        &None,
        &Some(arbiter),
        &None,
        &None,
    );
    client.fund_escrow(&escrow_id);

    env.as_contract(&client.address, || {
        let mut escrow: crate::types::Escrow = env
            .storage()
            .persistent()
            .get(&crate::types::DataKey::Escrow(escrow_id))
            .unwrap();
        escrow.status = EscrowStatus::Disputed;
        env.storage()
            .persistent()
            .set(&crate::types::DataKey::Escrow(escrow_id), &escrow);
    });

    client.resolve_dispute(&escrow_id, &0u32); // release to seller
    env.ledger()
        .with_mut(|l| l.sequence_number += APPEAL_WINDOW_LEDGERS + 1);
    client.claim_disputed_funds(&escrow_id);

    assert_eq!(token.balance(&seller), 1_950);
    assert_eq!(client.get_pending_fee(&collector, &token_id.address()), 50);
    assert_eq!(client.get_total_fees_collected(), 50);
    let escrow = client.get_escrow(&escrow_id).unwrap();
    assert_eq!(escrow.status, EscrowStatus::Released);
}
