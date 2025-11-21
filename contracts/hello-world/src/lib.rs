#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype, Env, Address, String, Vec
};

#[contracttype]
#[derive(Clone)]
pub struct Task {
    pub task_id: u64,
    pub description: String,
    pub reward_amount: i128,
    pub is_active: bool,
}

#[contracttype]
#[derive(Clone)]
pub struct UserReward {
    pub user: Address,
    pub total_earned: i128,
    pub completed_tasks: Vec<u64>,
}

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Admin,
    Task(u64),
    User(Address),
}

#[contract]
pub struct ChainRewardArena;

#[contractimpl]
impl ChainRewardArena {

    // Set or update admin
    pub fn set_admin(env: Env, new_admin: Address) {
        if let Some(current_admin) =
            env.storage().persistent().get::<_, Address>(&DataKey::Admin)
        {
            current_admin.require_auth(); // Only current admin can update
        }

        env.storage().persistent().set(&DataKey::Admin, &new_admin);
    }

    // Add new task
    pub fn add_task(env: Env, task_id: u64, description: String, reward_amount: i128) {

        let admin: Address = env.storage()
            .persistent()
            .get(&DataKey::Admin)
            .unwrap_or_else(|| panic!("Admin not set"));

        admin.require_auth(); // Only admin allowed

        if env.storage().persistent().get::<_, Task>(&DataKey::Task(task_id)).is_some() {
            panic!("Task already exists");
        }

        let task = Task {
            task_id,
            description,
            reward_amount,
            is_active: true,
        };

        env.storage().persistent().set(&DataKey::Task(task_id), &task);
    }

    // Deactivate task
    pub fn deactivate_task(env: Env, task_id: u64) {
        let admin: Address = env.storage()
            .persistent()
            .get(&DataKey::Admin)
            .unwrap_or_else(|| panic!("Admin not set"));

        admin.require_auth();

        let mut task: Task =
            env.storage()
                .persistent()
                .get(&DataKey::Task(task_id))
                .unwrap_or_else(|| panic!("Task not found"));

        task.is_active = false;

        env.storage().persistent().set(&DataKey::Task(task_id), &task);
    }

    // User completes task
    pub fn complete_task(env: Env, task_id: u64, user: Address) {
        user.require_auth();

        let task: Task =
            env.storage()
                .persistent()
                .get(&DataKey::Task(task_id))
                .unwrap_or_else(|| panic!("Task not found"));

        if !task.is_active {
            panic!("Task inactive");
        }

        let mut reward: UserReward =
            env.storage()
                .persistent()
                .get(&DataKey::User(user.clone()))
                .unwrap_or(UserReward {
                    user: user.clone(),
                    total_earned: 0,
                    completed_tasks: Vec::new(&env),
                });

        // Check if already completed
        for id in reward.completed_tasks.iter() {
            if id == task_id {
                panic!("Task already completed");
            }
        }

        reward.total_earned += task.reward_amount;
        reward.completed_tasks.push_back(task_id);

        env.storage().persistent().set(&DataKey::User(user), &reward);
    }

    // Get user data
    pub fn get_user_reward(env: Env, user: Address) -> UserReward {
        env.storage()
            .persistent()
            .get(&DataKey::User(user.clone()))
            .unwrap_or(UserReward {
                user: user.clone(),
                total_earned: 0,
                completed_tasks: Vec::new(&env),
            })
    }
}
