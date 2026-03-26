# OFIN Dashboard 用户使用手册

## 📚 目录
- [项目简介](#项目简介)
- [环境要求](#环境要求)
- [项目结构](#项目结构)
- [第一次运行流程](#第一次运行流程)
- [快速开始](#快速开始)
- [功能使用指南](#功能使用指南)
- [常见问题解答](#常见问题解答)
- [进阶使用](#进阶使用)

---

## 🌟 项目简介

OFIN Dashboard 是一个基于 Tauri + Vue 3 的跨平台桌面应用，用于管理和监控 OFIN (Open Federated Infrastructure Network) 分布式基础设施网络。

### 主要功能
- **节点身份管理**: 设备类型声明、Ed25519 身份密钥注册、离网自治
- **算力共享**: 实时算力监控、OCU 计费、资源隔离
- **技能市场**: IPFS 技能分发、WASM 沙箱执行、技能链编排
- **模型服务**: 联邦学习、推理卸载、E2EE 请求
- **任务流程**: 跨节点任务编排、审计日志、合规检查

### 技术栈
- **前端**: Vue 3.3.0 + TypeScript 5.0.0 + Vite 4.4.0
- **后端**: Rust + Tauri 1.0.0
- **UI**: Tailwind CSS 3.3.0 + Chart.js 4.3.0
- **状态管理**: Pinia 2.1.0

---

## 💻 环境要求

### 系统要求
- **操作系统**: Windows 10+, macOS 10.15+, Linux (主流发行版)
- **Node.js**: >= 16.0.0
- **Rust**: >= 1.60.0
- **内存**: >= 4GB RAM
- **存储**: >= 500MB 可用空间
- **网络**: 稳定的互联网连接（用于技能市场、模型服务等功能）

### 开发工具（可选）
- **IDE**: VS Code（推荐）
- **Git**: >= 2.0
- **浏览器**: Chrome/Edge/Firefox（最新版本）

---

## 📁 项目结构

### 目录结构图

```
OFIN/
├── 📄 配置文件
│   ├── package.json              # Node.js 依赖和脚本配置
│   ├── tsconfig.json            # TypeScript 编译配置
│   ├── vite.config.ts           # Vite 构建配置
│   ├── tailwind.config.js       # Tailwind CSS 配置
│   └── .gitignore              # Git 忽略文件
│
├── 📚 文档
│   ├── README.md               # 项目主文档
│   ├── TECH_STACK.md          # 技术栈文档
│   ├── DEVELOPMENT_GUIDE.md   # 开发指南
│   ├── MAINTENANCE_GUIDE.md   # 维护指南
│   ├── OFIN 功能需求规格说明书.md  # 功能需求文档
│   └── LICENSE                # MIT 许可证
│
├── 🎨 前端源码 (src/)
│   ├── App.vue               # 根组件
│   ├── main.ts               # 应用入口
│   ├── style.css             # 全局样式
│   └── components/           # Vue 组件
│       ├── MainView.vue              # 主视图（标签页容器）
│       ├── SkillMarketBrowser.vue    # 技能市场浏览器
│       ├── AuditLog.vue             # 实时审计日志
│       ├── ComputeMonitoringView.vue  # 算力监控视图
│       ├── ModelServiceView.vue       # 模型服务视图
│       └── TaskFlowView.vue          # 任务流程视图
│
├── ⚙️ 后端源码 (src-tauri/)
│   ├── Cargo.toml            # Rust 项目配置
│   ├── tauri.conf.json       # Tauri 应用配置
│   └── src/
│       └── main.rs             # Rust 主程序
│
├── 🏗️ 构建输出 (dist/)
│   ├── index.html             # HTML 入口
│   └── assets/               # 静态资源
│       ├── index-*.js          # JavaScript 打包文件
│       └── index-*.css         # CSS 打包文件
│
└── 📦 其他文件
    ├── ofin_client.rs         # OFIN 客户端代码
    └── .git/                 # Git 版本控制
```

### 文件说明

#### 配置文件
| 文件 | 用途 | 重要性 |
|------|------|--------|
| package.json | Node.js 依赖管理、脚本命令 | ⭐⭐⭐ |
| tsconfig.json | TypeScript 编译选项、路径别名 | ⭐⭐⭐ |
| vite.config.ts | Vite 构建配置、开发服务器 | ⭐⭐⭐ |
| tailwind.config.js | Tailwind CSS 主题定制 | ⭐⭐ |

#### 核心组件
| 组件 | 功能 | 文件位置 |
|------|------|----------|
| App.vue | 应用根组件、主题切换、系统状态 | [src/App.vue](file:///c:/Users/one/Documents/trae_projects/OFIN/src/App.vue) |
| MainView.vue | 标签页导航、视图容器 | [src/components/MainView.vue](file:///c:/Users/one/Documents/trae_projects/OFIN/src/components/MainView.vue) |
| SkillMarketBrowser.vue | 技能搜索、安装/卸载 | [src/components/SkillMarketBrowser.vue](file:///c:/Users/one/Documents/trae_projects/OFIN/src/components/SkillMarketBrowser.vue) |
| AuditLog.vue | 实时日志、自动滚动 | [src/components/AuditLog.vue](file:///c:/Users/one/Documents/trae_projects/OFIN/src/components/AuditLog.vue) |
| ComputeMonitoringView.vue | 算力监控、图表展示 | [src/components/ComputeMonitoringView.vue](file:///c:/Users/one/Documents/trae_projects/OFIN/src/components/ComputeMonitoringView.vue) |
| ModelServiceView.vue | 模型服务（开发中） | [src/components/ModelServiceView.vue](file:///c:/Users/one/Documents/trae_projects/OFIN/src/components/ModelServiceView.vue) |
| TaskFlowView.vue | 任务流程（开发中） | [src/components/TaskFlowView.vue](file:///c:/Users/one/Documents/trae_projects/OFIN/src/components/TaskFlowView.vue) |

#### 后端接口
| 命令 | 功能 | 参数 |
|------|------|------|
| get_system_status | 获取系统状态（网络、Token、OCU） | - |
| get_compute_providers | 获取附近算力提供者 | - |
| get_usage_stats | 获取使用统计（CPU、GPU、收益） | - |
| install_skill | 安装技能 | skillHash: string |
| uninstall_skill | 卸载技能 | skillHash: string |
| register_compute_provider | 注册为算力提供者 | - |
| unregister_compute_provider | 取消算力提供者注册 | - |

---

## 🚀 第一次运行流程

### 步骤 1：环境准备

#### 1.1 检查系统环境
```bash
# 检查 Node.js 版本
node --version  # 应该 >= 16.0.0

# 检查 Rust 版本（如果需要运行 Tauri）
rustc --version    # 应该 >= 1.60.0

# 检查 Git 版本
git --version      # 应该 >= 2.0
```

#### 1.2 安装依赖
```bash
# 进入项目目录
cd OFIN

# 安装 Node.js 依赖
npm install

# 等待安装完成（通常需要 1-3 分钟）
```

**预期输出**：
```
added 123 packages in 15s
```

### 步骤 2：启动开发服务器

#### 2.1 启动前端开发服务器
```bash
# 方式 1：仅启动前端（推荐用于快速开发）
npm run dev

# 方式 2：启动完整 Tauri 应用
npm run tauri dev
```

**预期输出**：
```
VITE v4.5.14  ready in 576 ms

  ➜  Local:   http://localhost:3000/
  ➜  Network: use --host to expose
  ➜  press h to show help
```

#### 2.2 验证启动成功
1. 打开浏览器访问：http://localhost:3000
2. 应该看到 OFIN Dashboard 界面
3. 检查浏览器控制台是否有错误

### 步骤 3：功能验证

#### 3.1 验证核心功能

**测试 1：主题切换**
- 点击右上角的 ☀️/🌙 按钮
- 验证暗黑/亮色模式切换正常

**测试 2：算力发布开关**
- 点击"发布算力"开关
- 验证开关状态变化
- 检查控制台日志：`Registering as compute provider` 或 `Unregistering as compute provider`

**测试 3：技能市场**
- 在左侧技能市场搜索技能
- 点击"安装"按钮
- 验证技能状态变为"已安装"
- 检查控制台日志：`Installing skill with hash: Qm123...`

**测试 4：算力监控**
- 切换到"算力监控"标签页
- 验证 CPU/GPU 图表正常显示
- 检查数据每 2 秒更新一次
- 点击"刷新"按钮验证算力提供者列表更新

**测试 5：审计日志**
- 在右侧审计日志查看实时日志
- 验证不同级别日志（正常、警告、拦截）显示正确
- 验证自动滚动功能正常

#### 3.2 检查数据流
```
用户操作 → 前端组件 → Tauri IPC → Rust 后端
    ↓
    ↓
    ↓
返回数据 → 前端更新 → 界面刷新
```

### 步骤 4：构建生产版本

#### 4.1 构建前端
```bash
# 构建生产版本（不包含类型检查）
npm run build

# 或构建并包含类型检查
npm run build:check
```

**预期输出**：
```
vite v4.5.14 building for production...
transforming...
✓ 43 modules transformed.
rendering chunks...
computing gzip size...
dist/index.html                   0.46 kB │ gzip:  0.31 kB
dist/assets/index-6b57131b.css    0.60 kB │ gzip:  0.27 kB
dist/assets/index-5d28363b.js   250.06 kB │ gzip: 90.99 kB
✓ built in 2.83s
```

#### 4.2 构建 Tauri 应用
```bash
# 构建 Tauri 桌面应用
npm run tauri build
```

**预期输出**：
```
   Compiling ofin-dashboard v0.0.0 ...
    Finished dev [unoptimized + debuginfo] target(s) in 45.23s
```

### 步骤 5：首次使用体验

#### 5.1 启动应用
- Windows: 双击 `src-tauri/target/release/ofin-dashboard.exe`
- macOS: 双击 `src-tauri/target/release/bundle/dmg/OFIN Dashboard.app`
- Linux: 运行 `src-tauri/target/release/ofin-dashboard`

#### 5.2 功能探索
1. **左侧技能市场**
   - 浏览可用技能
   - 搜索和筛选功能
   - 安装感兴趣的技能

2. **中间主视图**
   - 切换不同标签页（任务流、模型服务、算力监控）
   - 查看实时数据和图表

3. **右侧审计日志**
   - 监控系统事件
   - 查看操作历史

4. **顶部状态栏**
   - 查看网络连接状态
   - 监控 Token 余额
   - 观察 OCU 产出速率

---

## 🎯 快速开始

### 最快启动方式（3 步）

```bash
# 1. 安装依赖
npm install

# 2. 启动开发服务器
npm run dev

# 3. 打开浏览器
# 访问 http://localhost:3000
```

### 生产环境部署

```bash
# 1. 构建应用
npm run build

# 2. 启动应用
npm run tauri build

# 3. 运行构建的应用
# Windows: src-tauri/target/release/ofin-dashboard.exe
# macOS: src-tauri/target/release/bundle/dmg/OFIN Dashboard.app
# Linux: src-tauri/target/release/ofin-dashboard
```

---

## 📖 功能使用指南

### 1. 技能市场使用

#### 搜索技能
1. 在左侧"技能市场"面板
2. 在搜索框输入关键词（如"图像"、"NLP"）
3. 点击标签按钮进行筛选（如"AI"、"数据处理"）

#### 安装技能
1. 找到需要的技能
2. 点击"安装"按钮
3. 等待安装完成（通常 2-3 秒）
4. 技能状态变为"已安装"（绿色标签）

#### 卸载技能
1. 找到已安装的技能
2. 点击"卸载"按钮
3. 确认卸载操作
4. 技能状态恢复为未安装

### 2. 算力监控使用

#### 查看实时数据
1. 切换到"算力监控"标签页
2. 查看 CPU/GPU 使用率图表
3. 数据每 2 秒自动更新

#### 管理算力提供者
1. 查看附近算力提供者列表
2. 点击"刷新"按钮更新列表
3. 根据延迟（颜色）和价格选择提供者

#### 发布算力
1. 点击右上角"发布算力"开关
2. 开关变为蓝色表示已注册
3. 再次点击取消注册

### 3. 审计日志使用

#### 查看日志
1. 在右侧"实时审计日志"面板
2. 查看不同级别的日志：
   - 🟢 绿色：正常操作
   - 🟡 黄色：警告信息
   - 🔴 红色：拦截/错误

#### 自动滚动
1. 勾选"自动滚动"复选框
2. 新日志自动滚动到顶部
3. 取消勾选可手动查看历史日志

### 4. 主题切换

#### 切换模式
1. 点击右上角 ☀️/🌙 按钮
2. 在亮色和暗黑模式间切换
3. 系统自动保存偏好设置

---

## ❓ 常见问题解答

### 安装相关问题

#### Q1: npm install 失败
**问题**: `npm install` 执行失败

**解决方案**:
```bash
# 清理缓存
npm cache clean --force

# 删除 node_modules 和 package-lock.json
rm -rf node_modules package-lock.json

# 重新安装
npm install
```

#### Q2: 端口 3000 被占用
**问题**: 启动时提示端口已被占用

**解决方案**:
```bash
# 方式 1：修改端口
# 编辑 vite.config.ts，修改端口号
server: {
  port: 3001  # 改为其他端口
}

# 方式 2：查找并关闭占用进程
# Windows
netstat -ano | findstr :3000
taskkill /PID <进程ID> /F

# macOS/Linux
lsof -ti:3000
kill -9 <进程ID>
```

#### Q3: Tauri 构建失败
**问题**: `npm run tauri build` 执行失败

**解决方案**:
```bash
# 检查 Rust 工具链
rustc --version

# 更新 Rust
rustup update

# 清理构建缓存
cd src-tauri
cargo clean

# 重新构建
cargo build --release
```

### 运行时问题

#### Q4: 界面显示异常
**问题**: 界面样式错乱或组件不显示

**解决方案**:
```bash
# 清理浏览器缓存
# Chrome: Ctrl+Shift+Delete
# Firefox: Ctrl+Shift+Delete

# 清理 Vite 缓存
npm run clean

# 重新启动开发服务器
npm run dev
```

#### Q5: 技能安装失败
**问题**: 点击"安装"按钮后无响应

**解决方案**:
1. 检查网络连接
2. 查看浏览器控制台错误信息（F12）
3. 检查 Tauri 后端日志
4. 尝试重新安装

#### Q6: 图表不显示
**问题**: 算力监控图表不显示数据

**解决方案**:
1. 检查 Chart.js 依赖是否正确安装
2. 验证数据格式是否正确
3. 查看浏览器控制台是否有错误
4. 尝试刷新页面

---

## 🚀 进阶使用

### 自定义配置

#### 修改主题颜色
编辑 [tailwind.config.js](file:///c:/Users/one/Documents/trae_projects/OFIN/tailwind.config.js)：
```javascript
theme: {
  extend: {
    colors: {
      'ofin-primary': '#YOUR_COLOR',    // 修改主色调
      'ofin-secondary': '#YOUR_COLOR',  // 修改次要色调
      'ofin-accent': '#YOUR_COLOR',     // 修改强调色调
    }
  }
}
```

#### 修改窗口大小
编辑 [src-tauri/tauri.conf.json](file:///c:/Users/one/Documents/trae_projects/OFIN/src-tauri/tauri.conf.json)：
```json
"windows": [{
  "width": 1600,    // 修改窗口宽度
  "height": 1000,   // 修改窗口高度
  "minWidth": 900,   // 修改最小宽度
  "minHeight": 700    // 修改最小高度
}]
```

### 开发模式

#### 启用热重载
```bash
# 开发模式已默认启用
# 修改代码后自动刷新，无需重启
```

#### 调试模式
```bash
# 启动 Tauri 开发模式
npm run tauri dev

# 打开开发者工具
# Windows/Linux: F12
# macOS: Cmd+Option+I
```

### 性能优化

#### 减少构建体积
```bash
# 分析构建产物
npm run build

# 查看打包分析
# 使用 vite-plugin-visualizer 等工具
```

#### 优化加载速度
1. 使用代码分割
2. 启用懒加载
3. 优化图片资源
4. 使用 CDN 加速依赖下载

---

## 📊 数据流图

### 用户交互流程
```
用户操作
    ↓
前端组件捕获事件
    ↓
调用 Tauri API
    ↓
Rust 后端处理
    ↓
返回结果
    ↓
前端更新状态
    ↓
界面刷新
```

### 状态管理流程
```
App.vue (根状态)
    ↓
传递给子组件
    ↓
MainView.vue (标签页状态)
    ↓
传递给视图组件
    ↓
ComputeMonitoringView.vue (本地状态)
    ↓
调用 Tauri API
    ↓
更新界面
```

### 数据更新流程
```
定时器触发 (2秒间隔)
    ↓
调用 get_usage_stats
    ↓
Rust 返回新数据
    ↓
前端更新图表
    ↓
界面刷新
```

---

## 🔧 维护和更新

### 依赖更新
```bash
# 检查过时的依赖
npm outdated

# 更新依赖
npm update

# 更新特定依赖
npm update package-name
```

### 清理缓存
```bash
# 清理构建产物
npm run clean

# 清理所有缓存
npm cache clean --force

# 清理 Rust 构建缓存
cd src-tauri
cargo clean
```

### 版本检查
```bash
# 查看当前版本
npm list ofin-dashboard

# 查看 Rust 版本
cd src-tauri
cargo list
```

---

## 📞 获取帮助

### 文档资源
- **[README.md](file:///c:/Users/one/Documents/trae_projects/OFIN/README.md)** - 项目概览
- **[TECH_STACK.md](file:///c:/Users/one/Documents/trae_projects/OFIN/TECH_STACK.md)** - 技术栈详情
- **[DEVELOPMENT_GUIDE.md](file:///c:/Users/one/Documents/trae_projects/OFIN/DEVELOPMENT_GUIDE.md)** - 开发指南
- **[MAINTENANCE_GUIDE.md](file:///c:/Users/one/Documents/trae_projects/OFIN/MAINTENANCE_GUIDE.md)** - 维护指南

### 在线资源
- **Vue 3 文档**: https://vuejs.org/
- **Tauri 文档**: https://tauri.app/
- **Tailwind CSS 文档**: https://tailwindcss.com/
- **Rust 文档**: https://www.rust-lang.org/
- **TypeScript 文档**: https://www.typescriptlang.org/

### 社区支持
- **GitHub Issues**: 搜索已有问题或报告新问题
- **Stack Overflow**: 搜索技术问题解决方案
- **Discord**: 加入开发者社区讨论

---

## 📝 更新日志

### 版本历史
- **v1.0.0** (2024-03-26)
  - ✅ 初始版本发布
  - ✅ 完整功能实现
  - ✅ 完整文档体系
  - ✅ Git 仓库初始化

---

**祝您使用愉快！如有问题，请查阅文档或联系社区。**