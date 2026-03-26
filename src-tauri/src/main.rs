#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

use serde::Serialize;
use std::collections::HashMap;
use tokio::time::{sleep, Duration};

#[derive(Serialize)]
pub struct SystemStatus {
    network_connected: bool,
    token_balance: f64,
    ocu_rate: f64,
}

#[derive(Serialize)]
pub struct ComputeProvider {
    id: String,
    available_ocu: f32,
    price: f32,
    latency: u32,
}

#[derive(Serialize)]
pub struct UsageStats {
    cpu: u32,
    gpu: u32,
    earned: f64,
}

#[tauri::command]
async fn get_system_status() -> Result<SystemStatus, String> {
    // Mock implementation - replace with actual OFIN client integration
    Ok(SystemStatus {
        network_connected: true,
        token_balance: 1250.5,
        ocu_rate: 0.85,
    })
}

#[tauri::command]
async fn get_compute_providers() -> Result<Vec<ComputeProvider>, String> {
    // Mock implementation - replace with actual OFIN client integration
    sleep(Duration::from_millis(500)).await; // Simulate network delay
    
    Ok(vec![
        ComputeProvider {
            id: "node-001".to_string(),
            available_ocu: 15.2,
            price: 0.8,
            latency: 12,
        },
        ComputeProvider {
            id: "node-002".to_string(),
            available_ocu: 8.7,
            price: 0.6,
            latency: 25,
        },
        ComputeProvider {
            id: "node-003".to_string(),
            available_ocu: 22.1,
            price: 1.2,
            latency: 8,
        },
    ])
}

#[tauri::command]
async fn get_usage_stats() -> Result<UsageStats, String> {
    // Mock implementation - replace with actual system monitoring
    use rand::Rng;
    let mut rng = rand::thread_rng();
    
    Ok(UsageStats {
        cpu: rng.gen_range(0..100),
        gpu: rng.gen_range(0..100),
        earned: 1250.5 + rng.gen_range(0.0..1.0),
    })
}

#[tauri::command]
async fn install_skill(skill_hash: String) -> Result<(), String> {
    // Mock implementation - replace with actual skill installation
    println!("Installing skill with hash: {}", skill_hash);
    sleep(Duration::from_secs(2)).await; // Simulate installation time
    Ok(())
}

#[tauri::command]
async fn uninstall_skill(skill_hash: String) -> Result<(), String> {
    // Mock implementation - replace with actual skill uninstallation
    println!("Uninstalling skill with hash: {}", skill_hash);
    sleep(Duration::from_secs(1)).await; // Simulate uninstallation time
    Ok(())
}

#[tauri::command]
async fn register_compute_provider() -> Result<(), String> {
    // Mock implementation - replace with actual registration
    println!("Registering as compute provider");
    sleep(Duration::from_secs(1)).await;
    Ok(())
}

#[tauri::command]
async fn unregister_compute_provider() -> Result<(), String> {
    // Mock implementation - replace with actual unregistration
    println!("Unregistering as compute provider");
    sleep(Duration::from_secs(1)).await;
    Ok(())
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_system_status,
            get_compute_providers,
            get_usage_stats,
            install_skill,
            uninstall_skill,
            register_compute_provider,
            unregister_compute_provider
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}