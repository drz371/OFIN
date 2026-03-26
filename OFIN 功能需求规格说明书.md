# OFIN 功能需求规格说明书

## 1. 节点身份与网络管理
- [ ] FR-01: 设备类型声明（general / embodied）
- [ ] FR-02: Ed25519 身份密钥注册
- [ ] FR-03: 离网自治与状态缓存

## 2. 技能共享子系统
- [ ] FR-11: 技能以 IPFS 内容哈希分发（.wasm + skill.yaml）
- [ ] FR-12: skill.yaml 必须包含 name, input/output schema, permissions, tags
- [ ] FR-13: WASM 静态分析，拒绝危险 Host Function
- [ ] FR-14: 支持技能链编排（跨节点任务流）
- [ ] FR-15: 技能调用写入不可篡改审计日志

## 3. 模型共享子系统
- [ ] FR-21: 联邦学习 — 本地训练，上传加密梯度，Orchestrator 聚合（FedAvg）
- [ ] FR-22: 推理卸载 — 注册模型服务，E2EE 请求，结果仅请求方可解密
- [ ] FR-23: 模型版本与技能依赖绑定

## 4. 算力共享与调度子系统 ← 核心新增
- [ ] FR-61: 节点上报算力（CPU/GPU/NPU, max_concurrent_tasks）
- [ ] FR-62: 统一算力单位 OCU（OpenClaw Unit）定义
- [ ] FR-63: 算力借用流程：发现 → 匹配 → 加密执行
- [ ] FR-64: 资源隔离（cgroups/Job Objects） + 优先级抢占（本地 > 联邦）
- [ ] FR-65: 按 OCU 计费，支持动态定价策略（GPU 溢价、空闲折扣）
- [ ] FR-66: 所有外来任务必须在 WASM 沙箱中运行，可选 TEE

## 5. 合规与安全监管
- [ ] FR-31: Gateway 命令级合规检查
- [ ] FR-32: 具身节点低延迟模式（<1ms）
- [ ] FR-33: 高敏任务支持 Intel SGX / ARM TrustZone
- [ ] FR-34: 违规指令记录（时间、原因、法律依据）

## 6. 网络韧性与运维
- [ ] FR-51: Orchestrator 离线时本地任务队列缓存
- [ ] FR-52: 技能/模型热更新与版本回滚