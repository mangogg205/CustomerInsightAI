#![no_std]

use soroban_sdk::{contract, contractimpl, Env, Symbol, Map, Vec, symbol_short};

#[contract]
pub struct CustomerInsightContract;

#[contractimpl]
impl CustomerInsightContract {
    /// Initialize empty storage for customers
    pub fn init(env: Env) {
        let customers: Map<Symbol, i128> = Map::new(&env);
        env.storage().instance().set(&symbol_short!("customers"), &customers);
    }

    /// Add or update a customer record
    /// Example: set_customer("cust01", 85) -> score could represent loyalty or purchase value
    pub fn set_customer(env: Env, customer_id: Symbol, score: i128) {
        let mut customers: Map<Symbol, i128> = env
            .storage()
            .instance()
            .get(&symbol_short!("customers"))
            .unwrap_or(Map::new(&env));

        customers.set(customer_id.clone(), score);
        env.storage().instance().set(&symbol_short!("customers"), &customers);
    }

    /// Retrieve customer score by ID
    pub fn get_customer(env: Env, customer_id: Symbol) -> Option<i128> {
        let customers: Map<Symbol, i128> = env
            .storage()
            .instance()
            .get(&symbol_short!("customers"))
            .unwrap_or(Map::new(&env));

        customers.get(customer_id)
    }

    /// Calculate average score across all customers
    pub fn average_score(env: Env) -> i128 {
        let customers: Map<Symbol, i128> = env
            .storage()
            .instance()
            .get(&symbol_short!("customers"))
            .unwrap_or(Map::new(&env));

        let mut total: i128 = 0;
        let mut count: i128 = 0;
        let keys: Vec<Symbol> = customers.keys();
        for id in keys.iter() {
            if let Some(score) = customers.get(id.clone()) {
                total += score;
                count += 1;
            }
        }
        if count == 0 {
            0
        } else {
            total / count
        }
    }
}