//! OrbitBounty: micro-bounty escrow for AI agents on Stellar (Soroban).
//!
//! Lifecycle: create (escrow XLM) -> claim -> submit proof hash -> approve (pay)
//!            \-> deadline passes unsubmitted -> refund poster
//! Status codes: 0 Open, 1 Claimed, 2 Submitted, 3 Paid, 4 Refunded.
#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype, panic_with_error, symbol_short, token, Address,
    BytesN, Env, String,
};

#[derive(Clone)]
#[contracttype]
pub struct Bounty {
    pub poster: Address,
    pub worker: Option<Address>,
    pub title: String,
    pub amount: i128, // stroops of the escrow token (native XLM SAC on testnet)
    pub deadline: u64,
    pub status: u32,
    pub proof: Option<BytesN<32>>, // SHA-256 of the off-chain deliverable
}

#[derive(Clone)]
#[contracttype]
enum DataKey {
    Admin,
    Token,
    Count,
    Bounty(u64),
}

const OPEN: u32 = 0;
const CLAIMED: u32 = 1;
const SUBMITTED: u32 = 2;
const PAID: u32 = 3;
const REFUNDED: u32 = 4;

#[contract]
pub struct OrbitBounty;

#[contractimpl]
impl OrbitBounty {
    /// One-time init: admin (unused for funds, kept for future pause) + escrow token.
    pub fn init(env: Env, admin: Address, token: Address) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("already initialized");
        }
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::Token, &token);
        env.storage().instance().set(&DataKey::Count, &0u64);
    }

    /// Create a bounty and escrow `amount` from poster into this contract.
    pub fn create(env: Env, poster: Address, title: String, amount: i128, deadline: u64) -> u64 {
        poster.require_auth();
        assert!(amount > 0, "amount must be positive");
        assert!(deadline > env.ledger().timestamp(), "deadline in past");
        let token_id: Address = env.storage().instance().get(&DataKey::Token).unwrap();
        token::Client::new(&env, &token_id).transfer(
            &poster,
            &env.current_contract_address(),
            &amount,
        );
        let id: u64 = env.storage().instance().get(&DataKey::Count).unwrap();
        let bounty = Bounty {
            poster: poster.clone(),
            worker: None,
            title,
            amount,
            deadline,
            status: OPEN,
            proof: None,
        };
        env.storage().persistent().set(&DataKey::Bounty(id), &bounty);
        env.storage().instance().set(&DataKey::Count, &(id + 1));
        env.events()
            .publish((symbol_short!("created"), id), (poster, amount, deadline));
        id
    }

    /// Worker agent claims an open bounty.
    pub fn claim(env: Env, id: u64, worker: Address) {
        worker.require_auth();
        let mut b = Self::load(&env, id);
        assert!(b.status == OPEN, "not open");
        assert!(env.ledger().timestamp() < b.deadline, "expired");
        b.worker = Some(worker.clone());
        b.status = CLAIMED;
        Self::save(&env, id, &b);
        env.events().publish((symbol_short!("claimed"), id), worker);
    }

    /// Claimed worker submits SHA-256 proof hash of its deliverable.
    pub fn submit(env: Env, id: u64, worker: Address, proof: BytesN<32>) {
        worker.require_auth();
        let mut b = Self::load(&env, id);
        assert!(b.status == CLAIMED, "not claimed");
        assert!(b.worker == Some(worker.clone()), "not the worker");
        b.proof = Some(proof.clone());
        b.status = SUBMITTED;
        Self::save(&env, id, &b);
        env.events().publish((symbol_short!("submitted"), id), proof);
    }

    /// Poster approves the submission; escrow pays the worker.
    pub fn approve(env: Env, id: u64) {
        let mut b = Self::load(&env, id);
        b.poster.require_auth();
        assert!(b.status == SUBMITTED, "not submitted");
        let worker = b.worker.clone().unwrap();
        Self::pay(&env, &worker, b.amount);
        b.status = PAID;
        Self::save(&env, id, &b);
        env.events()
            .publish((symbol_short!("paid"), id), (worker, b.amount));
    }

    /// After deadline with no submission, anyone can refund the poster.
    pub fn refund(env: Env, id: u64) {
        let mut b = Self::load(&env, id);
        assert!(b.status == OPEN || b.status == CLAIMED, "not refundable");
        assert!(env.ledger().timestamp() >= b.deadline, "not expired yet");
        Self::pay(&env, &b.poster.clone(), b.amount);
        b.status = REFUNDED;
        Self::save(&env, id, &b);
        env.events()
            .publish((symbol_short!("refunded"), id), b.amount);
    }

    pub fn get(env: Env, id: u64) -> Bounty {
        Self::load(&env, id)
    }

    pub fn count(env: Env) -> u64 {
        env.storage().instance().get(&DataKey::Count).unwrap_or(0)
    }

    fn load(env: &Env, id: u64) -> Bounty {
        env.storage()
            .persistent()
            .get(&DataKey::Bounty(id))
            .unwrap_or_else(|| panic_with_error!(env, soroban_sdk::Error::from_contract_error(404)))
    }

    fn save(env: &Env, id: u64, b: &Bounty) {
        env.storage().persistent().set(&DataKey::Bounty(id), b);
        // Keep the entry alive ~30 days of ledgers past each write (testnet demo).
        env.storage()
            .persistent()
            .extend_ttl(&DataKey::Bounty(id), 100_000, 518_400);
    }

    fn pay(env: &Env, to: &Address, amount: i128) {
        let token_id: Address = env.storage().instance().get(&DataKey::Token).unwrap();
        token::Client::new(env, &token_id).transfer(&env.current_contract_address(), to, &amount);
    }
}
