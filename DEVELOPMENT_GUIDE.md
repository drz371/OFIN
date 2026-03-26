# OFIN Dashboard 开发指南

## 📚 目录
- [快速开始](#快速开始)
- [开发环境配置](#开发环境配置)
- [项目架构](#项目架构)
- [开发工作流](#开发工作流)
- [组件开发](#组件开发)
- [API 开发](#api-开发)
- [测试](#测试)
- [调试](#调试)
- [性能优化](#性能优化)
- [部署](#部署)

---

## 🚀 快速开始

### 环境要求
- **Node.js**: >= 16.0.0
- **Rust**: >= 1.60.0
- **包管理器**: npm >= 8.0.0
- **操作系统**: Windows, macOS, 或 Linux

### 安装步骤

1. **克隆项目**
```bash
git clone <repository-url>
cd OFIN
```

2. **安装前端依赖**
```bash
npm install
```

3. **启动开发服务器**
```bash
npm run dev
```

4. **启动完整应用 (Tauri)**
```bash
npm run tauri dev
```

---

## 🔧 开发环境配置

### VS Code 推荐扩展
```json
{
  "recommendations": [
    "vue.volar",
    "vue.vscode-typescript-vue-plugin",
    "dbaeumer.vscode-eslint",
    "esbenp.prettier-vscode",
    "rust-lang.rust-analyzer",
    "tauri-apps.tauri-vscode",
    "bradlc.vscode-tailwindcss"
  ]
}
```

### VS Code 设置
创建 `.vscode/settings.json`:
```json
{
  "typescript.tsdk": "node_modules/typescript/lib",
  "typescript.enablePromptUseWorkspaceTsdk": true,
  "tailwindCSS.experimental.classRegex": [
    ["cva\\(([^)]*)\\)", "[\"'`]([^\"'`]*).*?[\"'`]"],
    ["cn\\(([^)]*)\\)", "(?:'|\"|`)([^']*)(?:'|\"|`)"]
  ],
  "editor.formatOnSave": true,
  "editor.defaultFormatter": "esbenp.prettier-vscode",
  "editor.codeActionsOnSave": {
    "source.fixAll.eslint": true
  }
}
```

---

## 🏗️ 项目架构

### 前端架构
```
src/
├── components/          # Vue 组件
│   ├── AuditLog.vue                 # 审计日志组件
│   ├── ComputeMonitoringView.vue    # 算力监控组件
│   ├── MainView.vue                 # 主视图组件
│   ├── ModelServiceView.vue         # 模型服务组件
│   ├── SkillMarketBrowser.vue       # 技能市场组件
│   └── TaskFlowView.vue             # 任务流程组件
├── composables/         # 组合式函数 (如需要)
├── stores/             # Pinia 状态管理 (如需要)
├── utils/              # 工具函数 (如需要)
├── types/              # TypeScript 类型定义 (如需要)
├── App.vue             # 根组件
├── main.ts             # 应用入口
└── style.css           # 全局样式
```

### 后端架构
```
src-tauri/
├── src/
│   ├── main.rs         # Tauri 主入口
│   ├── commands/       # Tauri 命令 (如需要)
│   ├── models/        # 数据模型 (如需要)
│   └── utils/         # 工具函数 (如需要)
├── Cargo.toml          # Rust 依赖配置
└── tauri.conf.json     # Tauri 配置
```

---

## 🔄 开发工作流

### 1. 创建新功能分支
```bash
git checkout -b feature/your-feature-name
```

### 2. 开发流程
```bash
# 启动开发服务器
npm run dev

# 在另一个终端启动 Tauri (如需要)
npm run tauri dev
```

### 3. 代码质量检查
```bash
# TypeScript 类型检查
npm run type-check

# 代码格式化
npm run format

# 代码检查
npm run lint
```

### 4. 提交代码
```bash
git add .
git commit -m "feat: add your feature description"
```

### 5. 推送到远程
```bash
git push origin feature/your-feature-name
```

---

## 🎨 组件开发

### Vue 3 组件模板
```vue
<script setup lang="ts">
import { ref, onMounted } from 'vue'

// 定义 props
interface Props {
  title: string
  count?: number
}
const props = withDefaults(defineProps<Props>(), {
  count: 0
})

// 定义 emits
const emit = defineEmits<{
  (e: 'update', value: number): void
  (e: 'delete', id: string): void
}>()

// 响应式数据
const isLoading = ref(false)
const data = ref<any[]>([])

// 生命周期
onMounted(async () => {
  await fetchData()
})

// 方法
async function fetchData() {
  isLoading.value = true
  try {
    // 获取数据逻辑
  } finally {
    isLoading.value = false
  }
}
</script>

<template>
  <div class="p-4 bg-white rounded-lg shadow">
    <h2 class="text-xl font-bold mb-4">{{ title }}</h2>
    <div v-if="isLoading">Loading...</div>
    <div v-else>
      <!-- 组件内容 -->
    </div>
  </div>
</template>

<style scoped>
/* 组件特定样式 */
</style>
```

### Tailwind CSS 使用
```vue
<template>
  <!-- 布局 -->
  <div class="flex flex-col md:flex-row gap-4">
    
    <!-- 间距 -->
    <div class="p-4 m-2">
      
      <!-- 颜色 -->
      <div class="bg-ofin-primary text-white">
        
        <!-- 响应式 -->
        <div class="w-full md:w-1/2 lg:w-1/3">
          
          <!-- 状态 -->
          <button class="hover:bg-ofin-secondary active:scale-95 transition">
            Click me
          </button>
        </div>
      </div>
    </div>
  </div>
</template>
```

---

## 🔌 API 开发

### Tauri 命令模板
```rust
use serde::Serialize;
use tauri::State;

#[derive(Serialize)]
pub struct ResponseData {
    success: bool,
    data: serde_json::Value,
    message: String,
}

#[tauri::command]
async fn your_command(
    param1: String,
    param2: i32,
) -> Result<ResponseData, String> {
    // 处理逻辑
    Ok(ResponseData {
        success: true,
        data: serde_json::json!({ "result": "success" }),
        message: "Operation completed".to_string(),
    })
}

// 在 main() 中注册
fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            // 现有命令
            get_system_status,
            // 新命令
            your_command,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

### 前端调用 Tauri API
```typescript
import { invoke } from '@tauri-apps/api/tauri'

interface ResponseData {
  success: boolean
  data: any
  message: string
}

async function callYourCommand(param1: string, param2: number) {
  try {
    const response = await invoke<ResponseData>('your_command', {
      param1,
      param2
    })
    console.log('Success:', response)
    return response
  } catch (error) {
    console.error('Error:', error)
    throw error
  }
}
```

---

## 🧪 测试

### 单元测试 (Vitest)
```typescript
// tests/components/YourComponent.test.ts
import { describe, it, expect } from 'vitest'
import { mount } from '@vue/test-utils'
import YourComponent from '@/components/YourComponent.vue'

describe('YourComponent', () => {
  it('renders properly', () => {
    const wrapper = mount(YourComponent, {
      props: {
        title: 'Test Title'
      }
    })
    expect(wrapper.text()).toContain('Test Title')
  })
})
```

### Rust 测试
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_your_function() {
        let result = your_function().await;
        assert!(result.is_ok());
    }
}
```

### 运行测试
```bash
# 前端测试
npm run test

# Rust 测试
cd src-tauri
cargo test
```

---

## 🐛 调试

### 前端调试
1. **浏览器开发者工具**
   - 在 Tauri 开发模式下，按 `F12` 或 `Ctrl+Shift+I`
   - 使用 Vue DevTools 扩展

2. **Console 日志**
```typescript
console.log('Debug info:', data)
console.error('Error:', error)
console.warn('Warning:', warning)
```

### 后端调试
1. **Rust 日志**
```rust
println!("Debug info: {:?}", data);
eprintln!("Error: {:?}", error);
```

2. **使用 dbg! 宏**
```rust
let result = dbg!(calculate_something());
```

---

## ⚡ 性能优化

### 前端优化
1. **组件懒加载**
```typescript
const LazyComponent = defineAsyncComponent(() => 
  import('@/components/LazyComponent.vue')
)
```

2. **计算属性缓存**
```typescript
const expensiveValue = computed(() => {
  // 复杂计算
  return result
})
```

3. **虚拟滚动** (对于长列表)
```vue
<template>
  <RecycleScroller
    class="scroller"
    :items="items"
    :item-size="50"
    key-field="id"
  >
    <template #default="{ item }">
      <div>{{ item.name }}</div>
    </template>
  </RecycleScroller>
</template>
```

### 后端优化
1. **异步处理**
```rust
#[tauri::command]
async fn async_operation() -> Result<(), String> {
    // 使用异步操作
    tokio::time::sleep(Duration::from_secs(1)).await;
    Ok(())
}
```

2. **缓存结果**
```rust
use std::sync::Mutex;
use std::collections::HashMap;

lazy_static! {
    static ref CACHE: Mutex<HashMap<String, String>> = Mutex::new(HashMap::new());
}
```

---

## 📦 部署

### 构建生产版本
```bash
# 构建前端
npm run build

# 构建 Tauri 应用
npm run tauri build
```

### 构建产物
- **Windows**: `src-tauri/target/release/bundle/nsis/`
- **macOS**: `src-tauri/target/release/bundle/dmg/`
- **Linux**: `src-tauri/target/release/bundle/deb/` 或 `appimage/`

### 发布流程
1. 更新版本号
2. 更新 CHANGELOG.md
3. 创建 Git tag
4. 构建发布版本
5. 上传到发布平台

---

## 📖 最佳实践

### 代码风格
- 使用 TypeScript 严格模式
- 遵循 Vue 3 Composition API 最佳实践
- 使用有意义的变量和函数名
- 添加适当的注释

### 错误处理
```typescript
try {
  await someOperation()
} catch (error) {
  console.error('Operation failed:', error)
  // 用户友好的错误提示
}
```

### 安全性
- 验证所有用户输入
- 不要在前端存储敏感信息
- 使用 HTTPS 进行网络通信
- 定期更新依赖包

---

## 🔗 相关资源

- [Vue 3 文档](https://vuejs.org/)
- [Tauri 文档](https://tauri.app/)
- [Tailwind CSS 文档](https://tailwindcss.com/)
- [Rust 文档](https://www.rust-lang.org/)
- [TypeScript 文档](https://www.typescriptlang.org/)

---

## 💡 常见问题

### Q: 如何添加新的依赖？
```bash
# 前端依赖
npm install package-name

# 后端依赖
cd src-tauri
cargo add package-name
```

### Q: 如何解决构建错误？
```bash
# 清理缓存
npm run clean

# 重新安装依赖
npm run reinstall
```

### Q: 如何调试 Tauri 应用？
1. 使用 `npm run tauri dev` 启动
2. 在应用中按 `F12` 打开开发者工具
3. 查看控制台日志和网络请求

---

## 📞 支持

如有问题，请：
1. 查看本文档
2. 搜索已有 Issues
3. 创建新的 Issue 并提供详细信息