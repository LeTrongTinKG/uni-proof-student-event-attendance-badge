#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, String};

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Admin,
    Initialized,
    EventName,
    TotalCheckins,
    Checked(Address),
    Badge(Address),
}

#[contract]
pub struct UniProofContract;

#[contractimpl]
impl UniProofContract {
    /// Initialize the event.
    /// This function should be called once after deployment.
    pub fn init(env: Env, admin: Address, event_name: String) -> bool {
        admin.require_auth();

        let initialized: bool = env
            .storage()
            .instance()
            .get(&DataKey::Initialized)
            .unwrap_or(false);

        if initialized {
            return false;
        }

        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::EventName, &event_name);
        env.storage().instance().set(&DataKey::TotalCheckins, &0u32);
        env.storage().instance().set(&DataKey::Initialized, &true);

        true
    }

    /// Student checks in with their wallet address.
    /// Each wallet can only check in once.
    pub fn check_in(env: Env, student: Address, student_name: String) -> bool {
        student.require_auth();

        let initialized: bool = env
            .storage()
            .instance()
            .get(&DataKey::Initialized)
            .unwrap_or(false);

        if !initialized {
            return false;
        }

        let checked_key = DataKey::Checked(student.clone());

        let already_checked: bool = env
            .storage()
            .instance()
            .get(&checked_key)
            .unwrap_or(false);

        if already_checked {
            return false;
        }

        let total: u32 = env
            .storage()
            .instance()
            .get(&DataKey::TotalCheckins)
            .unwrap_or(0);

        let new_total = total + 1;

        env.storage().instance().set(&checked_key, &true);

        env.storage()
            .instance()
            .set(&DataKey::Badge(student.clone()), &student_name);

        env.storage()
            .instance()
            .set(&DataKey::TotalCheckins, &new_total);

        true
    }

    /// Check whether a wallet has already checked in.
    pub fn has_checked_in(env: Env, student: Address) -> bool {
        env.storage()
            .instance()
            .get(&DataKey::Checked(student))
            .unwrap_or(false)
    }

    /// Get the badge/student name attached to a wallet.
    pub fn get_badge(env: Env, student: Address) -> String {
        env.storage()
            .instance()
            .get(&DataKey::Badge(student))
            .unwrap_or(String::from_str(&env, "No badge found"))
    }

    /// Get total successful check-ins.
    pub fn total_checkins(env: Env) -> u32 {
        env.storage()
            .instance()
            .get(&DataKey::TotalCheckins)
            .unwrap_or(0)
    }

    /// Get event name.
    pub fn event_name(env: Env) -> String {
        env.storage()
            .instance()
            .get(&DataKey::EventName)
            .unwrap_or(String::from_str(&env, "No event initialized"))
    }

    /// Get admin wallet address.
    pub fn get_admin(env: Env) -> Address {
        env.storage()
            .instance()
            .get(&DataKey::Admin)
            .unwrap()
    }

    /// Check whether contract has been initialized.
    pub fn is_initialized(env: Env) -> bool {
        env.storage()
            .instance()
            .get(&DataKey::Initialized)
            .unwrap_or(false)
    }
}