# OFIN Dashboard 技术栈与开发指南

## 🛠️ 技术栈概览

### 前端技术栈
- **框架**: Vue 3.3.0 (Composition API)
- **语言**: TypeScript 5.0.0
- **构建工具**: Vite 4.4.0
- **UI 框架**: Tailwind CSS 3.3.0
- **状态管理**: Pinia 2.1.0
- **路由**: Vue Router 4.2.0
- **数据可视化**: Chart.js 4.3.0 + vue-chartjs 5.0.0
- **桌面集成**: Tauri API 1.0.0

### 后端技术栈
- **语言**: Rust (Edition 2021)
- **异步运行时**: Tokio 1.0
- **序列化**: serde + serde_json
- **桌面框架**: Tauri 1.0
- **随机数生成**: rand 0.8

### 开发工具
- **TypeScript 编译器**: vue-tsc 1.8.0
- **PostCSS**: 8.4.0
- **Autoprefixer**: 10.4.0

---

## 📋 操作命令

### 开发环境
```bash
# 启动开发服务器 (前端)
npm run dev

# 启动 Tauri 开发模式 (完整应用)
npm run tauri dev
```

### 构建与打包
```bash
# 类型检查 + 构建前端
npm run build

# 预览构建结果
npm run preview

# 构建 Tauri 应用
npm run tauri build
```

### 代码质量检查
```bash
# TypeScript 类型检查
npm run type-check

# 代码格式化
npm run format

# 代码检查
npm run lint
```

### 依赖管理
```bash
# 安装依赖
npm install

# 添加依赖
npm install <package-name>

# 添加开发依赖
npm install -D <package-name>

# 检查过时的依赖
npm outdated

# 更新依赖
npm update
```

### Rust 后端命令
```bash
# 进入 Rust 项目目录
cd src-tauri

# 检查代码
cargo check

# 运行测试
cargo test

# 代码检查
cargo clippy

# 构建优化版本
cargo build --release
```

---

## 🔧 维护流程

### 1. 代码开发流程
- **前端开发**: 在 `src/` 目录下开发 Vue 组件
- **后端开发**: 在 `src-tauri/src/` 目录下开发 Rust 代码
- **样式开发**: 使用 Tailwind CSS 类名，自定义配置在 `tailwind.config.js`

### 2. 项目结构
```
OFIN/
├── src/                    # Vue 前端源码
│   ├── components/         # Vue 组件
│   │   ├── AuditLog.vue
│   │   ├── ComputeMonitoringView.vue
│   │   ├── MainView.vue
│   │   ├── ModelServiceView.vue
│   │   ├── SkillMarketBrowser.vue
│   │   └── TaskFlowView.vue
│   ├── App.vue            # 根组件
│   ├── main.ts            # 入口文件
│   └── style.css          # 全局样式
├── src-tauri/             # Rust 后端源码
│   ├── src/
│   │   └── main.rs        # Tauri 主入口
│   ├── Cargo.toml         # Rust 依赖配置
│   └── tauri.conf.json    # Tauri 配置
├── dist/                  # 构建输出目录
├── package.json           # Node.js 依赖配置
├── tsconfig.json          # TypeScript 配置
├── vite.config.ts         # Vite 配置
└── tailwind.config.js     # Tailwind CSS 配置
```

### 3. 类型检查与质量保证
```bash
# TypeScript 类型检查
npm run type-check

# Rust 代码检查
cd src-tauri
cargo check
cargo clippy
```

### 4. 测试流程
```bash
# 前端测试 (需要配置测试框架)
npm run test

# Rust 测试
cd src-tauri
cargo test
```

### 5. 版本发布流程
1. 更新 `package.json` 中的版本号
2. 更新 `src-tauri/Cargo.toml` 中的版本号
3. 运行完整构建测试
4. 执行 `npm run tauri build` 生成安装包
5. 测试安装包功能完整性

### 6. 配置文件维护
- **Vite 配置**: [vite.config.ts](file:///c:/Users/one/Documents/trae_projects/OFIN/vite.config.ts) - 构建和开发服务器配置
- **TypeScript 配置**: [tsconfig.json](file:///c:/Users/one/Documents/trae_projects/OFIN/tsconfig.json) - 类型检查规则
- **Tailwind 配置**: [tailwind.config.js](file:///c:/Users/one/Documents/trae_projects/OFIN/tailwind.config.js) - 样式主题定制
- **Tauri 配置**: [src-tauri/tauri.conf.json](file:///c:/Users/one/Documents/trae_projects/OFIN/src-tauri/tauri.conf.json) - 应用打包和权限配置

### 7. 功能模块对应关系
- **节点身份管理**: [MainView.vue](file:///c:/Users/one/Documents/trae_projects/OFIN/src/components/MainView.vue)
- **算力监控**: [ComputeMonitoringView.vue](file:///c:/Users/one/Documents/trae_projects/OFIN/src/components/ComputeMonitoringView.vue)
- **技能市场**: [SkillMarketBrowser.vue](file:///c:/Users/one/Documents/trae_projects/OFIN/src/components/SkillMarketBrowser.vue)
- **模型服务**: [ModelServiceView.vue](file:///c:/Users/one/Documents/trae_projects/OFIN/src/components/ModelServiceView.vue)
- **任务流程**: [TaskFlowView.vue](file:///c:/Users/one/Documents/trae_projects/OFIN/src/components/TaskFlowView.vue)
- **审计日志**: [AuditLog.vue](file:///c:/Users/one/Documents/trae_projects/OFIN/src/components/AuditLog.vue)

### 8. 常见维护任务
- **添加新组件**: 在 `src/components/` 创建新 Vue 组件
- **添加新 API**: 在 `src-tauri/src/main.rs` 添加 Tauri 命令
- **更新样式**: 修改 `tailwind.config.js` 或组件中的 Tailwind 类名
- **性能优化**: 使用 Vite 的构建分析工具检查包大小
- **安全更新**: 定期运行 `npm audit` 和 `cargo audit`

---

## 🚀 快速开始

### 环境要求
- Node.js 16+
- Rust 1.60+
- npm 或 yarn

### 安装步骤
```bash
# 克隆项目
git clone <repository-url>
cd OFIN

# 安装前端依赖
npm install

# 启动开发服务器
npm run dev
```

### 开发流程
1. 启动开发服务器: `npm run dev`
2. 修改代码并实时预览
3. 运行类型检查: `npm run type-check`
4. 构建生产版本: `npm run build`

---

## 📊 项目特点

1. **跨平台桌面应用**: 使用 Tauri 构建，支持 Windows、macOS、Linux
2. **现代化前端**: Vue 3 + TypeScript + Vite 开发体验优秀
3. **高性能后端**: Rust 提供出色的性能和安全性
4. **响应式设计**: Tailwind CSS 支持快速 UI 开发
5. **类型安全**: 全栈 TypeScript + Rust 确保代码质量

---

## 🔐 安全注意事项

- 不要在代码中硬编码敏感信息
- 使用环境变量管理配置
- 定期更新依赖包以修复安全漏洞
- 遵循最小权限原则配置 Tauri 权限

---

## 📝 开发规范

### 前端开发规范
- 使用 TypeScript 严格模式
- 遵循 Vue 3 Composition API 最佳实践
- 使用 Tailwind CSS 进行样式开发
- 组件命名使用 PascalCase
- 文件命名使用 PascalCase (组件) 或 kebab-case (工具函数)

### 后端开发规范
- 遵循 Rust 官方代码风格
- 使用 `cargo clippy` 进行代码检查
- 为公共 API 添加文档注释
- 错误处理要明确和详细

---

## 🤝 贡献指南

1. Fork 项目
2. 创建特性分支 (`git checkout -b feature/AmazingFeature`)
3. 提交更改 (`git commit -m 'Add some AmazingFeature'`)
4. 推送到分支 (`git push origin feature/AmazingFeature`)
5. 开启 Pull Request

---

## 📄 许可证

本项目采用 MIT 许可证 - 查看 LICENSE 文件了解详情