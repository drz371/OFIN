# OFIN Dashboard

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Vue 3](https://img.shields.io/badge/Vue-3.3.0-4FC08D?logo=vue.js)](https://vuejs.org/)
[![Rust](https://img.shields.io/badge/Rust-1.60+-DEA584?logo=rust)](https://www.rust-lang.org/)
[![Tauri](https://img.shields.io/badge/Tauri-1.0-FFC131?logo=tauri)](https://tauri.app/)

OFIN Dashboard 是一个基于 Tauri + Vue 3 的跨平台桌面应用，用于管理和监控 OFIN (Open Federated Infrastructure Network) 分布式基础设施网络。

## 🌟 功能特性

- **节点身份管理**: 设备类型声明、Ed25519 身份密钥注册、离网自治
- **算力共享**: 实时算力监控、OCU 计费、资源隔离
- **技能市场**: IPFS 技能分发、WASM 沙箱执行、技能链编排
- **模型服务**: 联邦学习、推理卸载、E2EE 请求
- **任务流程**: 跨节点任务编排、审计日志、合规检查
- **数据可视化**: 实时图表展示、性能监控、使用统计

## 🛠️ 技术栈

### 前端
- **框架**: Vue 3.3.0 (Composition API)
- **语言**: TypeScript 5.0.0
- **构建工具**: Vite 4.4.0
- **UI 框架**: Tailwind CSS 3.3.0
- **状态管理**: Pinia 2.1.0
- **路由**: Vue Router 4.2.0
- **图表**: Chart.js 4.3.0 + vue-chartjs 5.0.0

### 后端
- **语言**: Rust (Edition 2021)
- **异步运行时**: Tokio 1.0
- **桌面框架**: Tauri 1.0
- **序列化**: serde + serde_json

## 📋 快速开始

### 环境要求
- **Node.js**: >= 16.0.0
- **Rust**: >= 1.60.0
- **npm**: >= 8.0.0
- **操作系统**: Windows, macOS, 或 Linux

### 安装步骤

```bash
# 克隆项目
git clone <repository-url>
cd OFIN

# 安装依赖
npm install

# 启动开发服务器
npm run dev

# 启动完整应用 (Tauri)
npm run tauri dev
```

## 🚀 常用命令

### 开发
```bash
npm run dev              # 启动前端开发服务器
npm run tauri dev        # 启动 Tauri 开发模式
```

### 构建
```bash
npm run build            # 构建前端
npm run tauri build      # 构建 Tauri 应用
npm run preview          # 预览构建结果
```

### 代码质量
```bash
npm run type-check       # TypeScript 类型检查
npm run lint             # 代码检查
npm run format           # 代码格式化
```

### 测试
```bash
npm run test             # 运行测试
npm run test:ui          # 运行测试 UI
```

### 维护
```bash
npm run clean            # 清理构建产物
npm run reinstall        # 重新安装依赖
```

## 📁 项目结构

```
OFIN/
├── src/                      # Vue 前端源码
│   ├── components/           # Vue 组件
│   │   ├── AuditLog.vue
│   │   ├── ComputeMonitoringView.vue
│   │   ├── MainView.vue
│   │   ├── ModelServiceView.vue
│   │   ├── SkillMarketBrowser.vue
│   │   └── TaskFlowView.vue
│   ├── App.vue              # 根组件
│   ├── main.ts              # 入口文件
│   └── style.css            # 全局样式
├── src-tauri/               # Rust 后端源码
│   ├── src/
│   │   └── main.rs          # Tauri 主入口
│   ├── Cargo.toml           # Rust 依赖配置
│   └── tauri.conf.json      # Tauri 配置
├── dist/                    # 构建输出目录
├── package.json             # Node.js 依赖配置
├── tsconfig.json            # TypeScript 配置
├── vite.config.ts           # Vite 配置
├── tailwind.config.js       # Tailwind CSS 配置
├── TECH_STACK.md            # 技术栈文档
├── DEVELOPMENT_GUIDE.md     # 开发指南
└── MAINTENANCE_GUIDE.md     # 维护指南
```

## 📚 文档

- **[技术栈文档](./TECH_STACK.md)**: 详细的技术栈介绍和配置说明
- **[开发指南](./DEVELOPMENT_GUIDE.md)**: 完整的开发流程和最佳实践
- **[维护指南](./MAINTENANCE_GUIDE.md)**: 日常维护和故障排除指南
- **[功能需求规格说明书](./OFIN%20功能需求规格说明书.md)**: 功能需求详细说明

## 🎯 核心功能模块

### 1. 节点身份管理
- 设备类型声明 (general / embodied)
- Ed25519 身份密钥注册
- 离网自治与状态缓存

### 2. 算力共享与调度
- 节点算力上报 (CPU/GPU/NPU)
- 统一算力单位 OCU (OpenClaw Unit)
- 算力借用流程：发现 → 匹配 → 加密执行
- 资源隔离与优先级抢占
- 动态定价策略

### 3. 技能共享子系统
- IPFS 内容哈希分发 (.wasm + skill.yaml)
- WASM 静态分析与安全检查
- 技能链编排 (跨节点任务流)
- 不可篡改审计日志

### 4. 模型共享子系统
- 联邦学习 (本地训练 + 梯度聚合)
- 推理卸载 (E2EE 请求)
- 模型版本与技能依赖绑定

### 5. 合规与安全监管
- Gateway 命令级合规检查
- 具身节点低延迟模式 (<1ms)
- 高敏任务支持 TEE (Intel SGX / ARM TrustZone)
- 违规指令记录

### 6. 网络韧性与运维
- Orchestrator 离线时本地任务队列缓存
- 技能/模型热更新与版本回滚

## 🔧 开发工作流

1. **创建功能分支**
   ```bash
   git checkout -b feature/your-feature-name
   ```

2. **开发与测试**
   ```bash
   npm run dev
   npm run type-check
   npm run test
   ```

3. **提交代码**
   ```bash
   git add .
   git commit -m "feat: add your feature description"
   ```

4. **推送分支**
   ```bash
   git push origin feature/your-feature-name
   ```

## 🐛 故障排除

### 常见问题

**应用无法启动**
```bash
npm run clean
npm run reinstall
npm run build
```

**构建失败**
```bash
npm run type-check
cd src-tauri
cargo check
```

**性能问题**
- 检查浏览器开发者工具 Performance 面板
- 优化组件渲染和数据处理
- 使用虚拟滚动优化长列表

更多故障排除方案请参考 [维护指南](./MAINTENANCE_GUIDE.md)。

## 🔒 安全性

- 所有外来任务在 WASM 沙箱中运行
- 支持可信执行环境 (TEE)
- 端到端加密 (E2EE) 通信
- 不可篡改的审计日志
- 最小权限原则

## 📊 性能指标

- **首次内容绘制 (FCP)**: < 1.5s
- **最大内容绘制 (LCP)**: < 2.5s
- **API 响应时间**: < 500ms
- **错误率**: < 0.1%

## 🤝 贡献指南

1. Fork 项目
2. 创建特性分支 (`git checkout -b feature/AmazingFeature`)
3. 提交更改 (`git commit -m 'Add some AmazingFeature'`)
4. 推送到分支 (`git push origin feature/AmazingFeature`)
5. 开启 Pull Request

## 📄 许可证

本项目采用 MIT 许可证 - 查看 [LICENSE](./LICENSE) 文件了解详情。

## 👥 团队

- **项目维护**: OFIN Team
- **技术支持**: [联系方式]

## 🔗 相关链接

- [Vue 3 文档](https://vuejs.org/)
- [Tauri 文档](https://tauri.app/)
- [Tailwind CSS 文档](https://tailwindcss.com/)
- [Rust 文档](https://www.rust-lang.org/)
- [TypeScript 文档](https://www.typescriptlang.org/)

## 📞 支持

如有问题或建议，请：
1. 查看 [文档](./TECH_STACK.md)
2. 搜索已有 [Issues](../../issues)
3. 创建新的 [Issue](../../issues/new)

---

**OFIN Dashboard** - 构建去中心化基础设施网络的未来