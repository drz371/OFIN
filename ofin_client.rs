//! OFIN Client Core Library
//! 
//! 提供 OFIN 网络的核心功能，包括技能管理、远程计算和联邦学习
//! 
//! 主要功能：
//! - 技能加载与验证
//! - 远程算力请求
//! - 联邦学习任务管理

use std::collections::HashSet;
use std::time::Duration;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use wasmtime::{Engine, Module};
use tokio::sync::mpsc;
use tokio::time::timeout;
use serde_yaml;

/// 技能相关错误类型
/// 
/// 表示技能加载、验证和编译过程中可能出现的各种错误
#[derive(Error, Debug)]
pub enum SkillError {
    /// IPFS 下载失败
    #[error("IPFS download failed: {0}")]
    IpfsDownload(String),
    
    /// 技能验证失败（YAML 解析或格式错误）
    #[error("Skill validation failed: {0}")]
    Validation(String),
    
    /// WASM 模块编译失败
    #[error("WASM module compilation failed: {0}")]
    WasmCompilation(String),
    
    /// 检测到危险的主机函数调用
    #[error("Dangerous host function detected: {0}")]
    DangerousHostFunction(String),
    
    /// 权限检查失败
    #[error("Permission denied: {0}")]
    PermissionDenied(String),
}

/// 远程计算相关错误类型
/// 
/// 表示算力请求、节点发现和任务执行过程中可能出现的错误
#[derive(Error, Debug)]
pub enum ComputeError {
    /// 没有可用的计算节点
    #[error("No available compute nodes")]
    NoAvailableNode,
    
    /// 端到端加密通道建立失败
    #[error("E2EE channel establishment failed: {0}")]
    E2eeFailure(String),
    
    /// 任务提交失败
    #[error("Task submission failed: {0}")]
    TaskSubmission(String),
    
    /// 资源分配失败
    #[error("Resource allocation failed: {0}")]
    ResourceAllocation(String),
}

/// 联邦学习相关错误类型
/// 
/// 表示联邦任务提案、投票和资源协调过程中可能出现的错误
#[derive(Error, Debug)]
pub enum OFINError {
    /// 合规性检查失败
    #[error("Compliance violation: {0}")]
    ComplianceViolation(String),
    
    /// 资源不足
    #[error("Insufficient resources: {0}")]
    InsufficientResources(String),
    
    /// 联邦学习超时
    #[error("Federation timeout")]
    FederationTimeout,
    
    /// 任务提案被拒绝
    #[error("Task proposal rejected: {0}")]
    TaskRejected(String),
    
    /// 网络通信错误
    #[error("Network error: {0}")]
    NetworkError(String),
}

/// 技能清单结构体
/// 
/// 描述技能的元数据信息，存储在 skill.yaml 文件中
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillManifest {
    /// 技能名称
    pub name: String,
    
    /// 输入数据格式定义（JSON Schema）
    pub input_schema: serde_json::Value,
    
    /// 输出数据格式定义（JSON Schema）
    pub output_schema: serde_json::Value,
    
    /// 技能所需权限列表
    pub permissions: Vec<String>,
    
    /// 技能标签，用于分类和搜索
    pub tags: Vec<String>,
}

/// 计算任务结构体
/// 
/// 描述需要远程执行的计算任务
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComputeTask {
    /// 任务唯一标识符
    pub task_id: String,
    
    /// WASM 模块字节码
    pub wasm_module: Vec<u8>,
    
    /// 输入数据
    pub input_data: Vec<u8>,
    
    /// 任务优先级（0-255，数值越高优先级越高）
    pub priority: u8,
    
    /// 任务超时时间（毫秒）
    pub timeout_ms: u64,
}

/// 计算会话结构体
/// 
/// 表示远程计算任务的执行会话，包含结果流和状态信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComputeSession {
    /// 会话唯一标识符
    pub session_id: String,
    
    /// 结果接收通道，用于流式获取计算结果
    pub result_channel: mpsc::Receiver<Vec<u8>>,
    
    /// 会话当前状态
    pub status: ComputeSessionStatus,
}

/// 计算会话状态枚举
/// 
/// 表示远程计算任务的不同执行阶段
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ComputeSessionStatus {
    /// 任务已提交，等待执行
    Pending,
    
    /// 任务正在执行中
    Running,
    
    /// 任务执行完成
    Completed,
    
    /// 任务执行失败，包含错误信息
    Failed(String),
}

/// 联邦学习配置结构体
/// 
/// 定义联邦学习任务的参数和约束条件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FederatedConfig {
    /// 模型 URI，指向要训练的模型
    pub model_uri: String,
    
    /// 最小参与节点数
    pub min_participants: u32,
    
    /// 最大迭代次数
    pub max_iterations: u32,
    
    /// 收敛阈值
    pub convergence_threshold: f32,
    
    /// 隐私保护级别
    pub privacy_level: PrivacyLevel,
}

/// 隐私保护级别枚举
/// 
/// 定义联邦学习中不同级别的隐私保护机制
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PrivacyLevel {
    /// 基础隐私保护，仅加密通信
    Basic,
    
    /// 差分隐私，添加噪声保护个体数据
    Differential,
    
    /// 同态加密，支持加密状态下的计算
    Homomorphic,
}

/// 任务 ID 类型别名
pub type TaskId = String;

/// 允许的权限列表
/// 
/// 定义技能可以请求的安全权限范围
const ALLOWED_PERMISSIONS: &[&str] = [
    "file_read",      // 文件读取权限
    "file_write",     // 文件写入权限
    "network_http",   // HTTP 网络访问权限
    "network_websocket", // WebSocket 网络访问权限
    "compute_basic",  // 基础计算权限
    "compute_gpu",    // GPU 计算权限
];

/// 危险的主机函数列表
/// 
/// 定义不允许在 WASM 模块中调用的危险系统函数
const DANGEROUS_HOST_FUNCTIONS: &[&str] = [
    "env.exec",   // 执行系统命令
    "env.system", // 系统调用
    "env.fork",   // 进程分叉
    "env.kill",   // 进程终止
    "env.mmap",   // 内存映射
    "env.munmap", // 内存取消映射
];

/// 加载并验证技能
/// 
/// 从 IPFS 下载技能文件，验证权限和安全性，然后编译 WASM 模块
/// 
/// # 参数
/// - `skill_hash`: 技能的 IPFS 内容哈希
/// 
/// # 返回值
/// - `Ok(Module)`: 成功加载并验证的 WASM 模块
/// - `Err(SkillError)`: 加载或验证过程中出现的错误
/// 
/// # 流程
/// 1. 从 IPFS 下载 .wasm 文件和 skill.yaml
/// 2. 解析并验证技能清单
/// 3. 检查权限是否在白名单内
/// 4. 编译 WASM 模块
/// 5. 静态分析主机函数调用
pub async fn load_and_validate_skill(skill_hash: &str) -> Result<Module, SkillError> {
    let ipfs_client = IpfsClient::new();
    
    // 下载 WASM 字节码
    let wasm_bytes = ipfs_client.download(&format!("{}.wasm", skill_hash))
        .await
        .map_err(|e| SkillError::IpfsDownload(e.to_string()))?;
    
    // 下载技能清单文件
    let manifest_bytes = ipfs_client.download(&format!("{}.yaml", skill_hash))
        .await
        .map_err(|e| SkillError::IpfsDownload(e.to_string()))?;
    
    // 解析 YAML 清单
    let manifest: SkillManifest = serde_yaml::from_slice(&manifest_bytes)
        .map_err(|e| SkillError::Validation(format!("Invalid YAML: {}", e)))?;
    
    // 验证权限
    validate_permissions(&manifest.permissions)?;
    
    // 编译 WASM 模块
    let engine = Engine::default();
    let module = Module::new(&engine, &wasm_bytes)
        .map_err(|e| SkillError::WasmCompilation(e.to_string()))?;
    
    // 验证主机函数调用
    validate_host_functions(&module)?;
    
    Ok(module)
}

/// 验证权限列表
/// 
/// 检查技能请求的权限是否在允许的白名单内
/// 
/// # 参数
/// - `permissions`: 技能请求的权限列表
/// 
/// # 返回值
/// - `Ok(())`: 所有权限都在允许范围内
/// - `Err(SkillError)`: 发现不允许的权限
fn validate_permissions(permissions: &[String]) -> Result<(), SkillError> {
    let allowed_set: HashSet<&str> = ALLOWED_PERMISSIONS.iter().copied().collect();
    
    // 检查每个权限是否在白名单内
    for permission in permissions {
        if !allowed_set.contains(permission.as_str()) {
            return Err(SkillError::PermissionDenied(
                format!("Permission '{}' is not allowed", permission)
            ));
        }
    }
    Ok(())
}

/// 验证主机函数调用
/// 
/// 静态分析 WASM 模块的导入函数，检测危险的主机函数调用
/// 
/// # 参数
/// - `module`: 要验证的 WASM 模块
/// 
/// # 返回值
/// - `Ok(())`: 没有检测到危险函数调用
/// - `Err(SkillError)`: 检测到危险的主机函数
fn validate_host_functions(module: &Module) -> Result<(), SkillError> {
    let dangerous_set: HashSet<&str> = DANGEROUS_HOST_FUNCTIONS.iter().copied().collect();
    
    // 检查每个导入函数
    for import in module.imports() {
        let import_name = import.name();
        if dangerous_set.contains(import_name) {
            return Err(SkillError::DangerousHostFunction(
                format!("Dangerous host function detected: {}", import_name)
            ));
        }
    }
    Ok(())
}

/// 请求远程计算资源
/// 
/// 发现可用算力节点，建立安全通道，并提交计算任务
/// 
/// # 参数
/// - `task`: 要执行的计算任务
/// - `ocu`: 所需的算力单位数量
/// 
/// # 返回值
/// - `Ok(ComputeSession)`: 成功创建的计算会话，包含结果流
/// - `Err(ComputeError)`: 请求过程中出现的错误
/// 
/// # 流程
/// 1. 查询 Orchestrator 获取可用节点
/// 2. 选择最优节点（基于延迟和可用算力）
/// 3. 建立端到端加密通道
/// 4. 提交任务并获取会话 ID
/// 5. 启动后台任务接收结果
pub async fn request_remote_compute(
    task: ComputeTask, 
    ocu: f32
) -> Result<ComputeSession, ComputeError> {
    let orchestrator_client = OrchestratorClient::new();
    
    // 查询可用节点
    let available_nodes = orchestrator_client.get_available_nodes(ocu)
        .await
        .map_err(|e| ComputeError::ResourceAllocation(e.to_string()))?;
    
    // 检查是否有可用节点
    if available_nodes.is_empty() {
        return Err(ComputeError::NoAvailableNode);
    }
    
    // 选择最优节点
    let selected_node = select_best_node(&available_nodes, ocu);
    
    // 建立端到端加密通道
    let e2ee_channel = E2eeChannel::establish(&selected_node.endpoint)
        .await
        .map_err(|e| ComputeError::E2eeFailure(e.to_string()))?;
    
    // 创建结果通道
    let (result_tx, result_rx) = mpsc::channel(32);
    
    // 提交任务
    let session_id = e2ee_channel.submit_task(task)
        .await
        .map_err(|e| ComputeError::TaskSubmission(e.to_string()))?;
    
    // 启动后台任务接收结果
    tokio::spawn(async move {
        while let Some(result) = e2ee_channel.receive_result().await {
            if result_tx.send(result).await.is_err() {
                break;
            }
        }
    });
    
    // 返回计算会话
    Ok(ComputeSession {
        session_id,
        result_channel: result_rx,
        status: ComputeSessionStatus::Pending,
    })
}

/// 选择最优计算节点
/// 
/// 根据延迟和可用算力选择最适合的节点
/// 
/// # 参数
/// - `nodes`: 可用节点列表
/// - `required_ocu`: 所需的最小算力
/// 
/// # 返回值
/// - 最优节点的引用
/// 
/// # 选择策略
/// 1. 过滤掉算力不足的节点
/// 2. 选择延迟最低的节点
/// 3. 如果没有符合条件的节点，返回第一个节点
fn select_best_node(nodes: &[ComputeNode], required_ocu: f32) -> &ComputeNode {
    nodes.iter()
        .filter(|node| node.available_ocu >= required_ocu)
        .min_by(|a, b| {
            a.latency.partial_cmp(&b.latency)
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .unwrap_or(&nodes[0])
}

/// 提出联邦学习任务
/// 
/// 广播联邦学习任务提案，等待节点投票，返回任务 ID
/// 
/// # 参数
/// - `model_uri`: 要训练的模型 URI
/// - `config`: 联邦学习配置参数
/// 
/// # 返回值
/// - `Ok(TaskId)`: 成功创建的任务 ID
/// - `Err(OFINError)`: 提案过程中出现的错误
/// 
/// # 流程
/// 1. 创建任务提案
/// 2. 广播提案到网络
/// 3. 等待节点投票（30秒超时）
/// 4. 检查是否达到最小参与节点数
/// 5. 返回任务 ID 或错误
pub async fn propose_federated_task(
    model_uri: &str, 
    config: FederatedConfig
) -> Result<TaskId, OFINError> {
    let federation_client = FederationClient::new();
    
    // 创建任务提案
    let task_proposal = FederationTaskProposal {
        model_uri: model_uri.to_string(),
        config: config.clone(),
        proposer_id: get_node_id(),
        timestamp: std::time::SystemTime::now(),
    };
    
    // 广播提案
    let task_id = federation_client.broadcast_proposal(&task_proposal)
        .await
        .map_err(|e| OFINError::NetworkError(e.to_string()))?;
    
    // 设置投票超时时间
    let vote_timeout = Duration::from_secs(30);
    
    // 等待投票结果
    match timeout(vote_timeout, federation_client.wait_for_votes(&task_id)).await {
        Ok(Ok(votes)) => {
            // 检查是否达到最小参与节点数
            if votes.approved_count >= config.min_participants {
                Ok(task_id)
            } else {
                Err(OFINError::InsufficientResources(
                    format!("Only {} nodes approved, need {}", 
                           votes.approved_count, config.min_participants)
                ))
            }
        }
        Ok(Err(e)) => Err(OFINError::TaskRejected(e.to_string())),
        Err(_) => Err(OFINError::FederationTimeout),
    }
}

struct IpfsClient;
impl IpfsClient {
    fn new() -> Self { Self }
    async fn download(&self, _cid: &str) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        Ok(vec![])
    }
}

struct OrchestratorClient;
impl OrchestratorClient {
    fn new() -> Self { Self }
    async fn get_available_nodes(&self, _ocu: f32) -> Result<Vec<ComputeNode>, Box<dyn std::error::Error>> {
        Ok(vec![])
    }
}

struct E2eeChannel;
impl E2eeChannel {
    async fn establish(_endpoint: &str) -> Result<Self, Box<dyn std::error::Error>> {
        Ok(Self)
    }
    async fn submit_task(&self, _task: ComputeTask) -> Result<String, Box<dyn std::error::Error>> {
        Ok("session_123".to_string())
    }
    async fn receive_result(&self) -> Option<Vec<u8>> {
        None
    }
}

struct FederationClient;
impl FederationClient {
    fn new() -> Self { Self }
    async fn broadcast_proposal(&self, _proposal: &FederationTaskProposal) -> Result<TaskId, Box<dyn std::error::Error>> {
        Ok("fed_task_456".to_string())
    }
    async fn wait_for_votes(&self, _task_id: &str) -> Result<VoteResult, Box<dyn std::error::Error>> {
        Ok(VoteResult { approved_count: 0, total_count: 0 })
    }
}

#[derive(Debug, Clone)]
struct ComputeNode {
    endpoint: String,
    available_ocu: f32,
    latency: f32,
}

#[derive(Debug, Clone)]
struct FederationTaskProposal {
    model_uri: String,
    config: FederatedConfig,
    proposer_id: String,
    timestamp: std::time::SystemTime,
}

#[derive(Debug, Clone)]
struct VoteResult {
    approved_count: u32,
    total_count: u32,
}

fn get_node_id() -> String {
    "node_001".to_string()
}