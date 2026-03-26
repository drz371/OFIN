# OFIN Dashboard 维护指南

## 📋 目录
- [日常维护任务](#日常维护任务)
- [依赖管理](#依赖管理)
- [性能监控](#性能监控)
- [故障排除](#故障排除)
- [安全维护](#安全维护)
- [备份与恢复](#备份与恢复)
- [版本管理](#版本管理)
- [日志管理](#日志管理)

---

## 🔧 日常维护任务

### 每日检查清单
- [ ] 检查应用运行状态
- [ ] 查看错误日志
- [ ] 监控系统资源使用情况
- [ ] 检查网络连接状态

### 每周维护任务
- [ ] 运行依赖安全审计
- [ ] 检查性能指标
- [ ] 清理临时文件和缓存
- [ ] 备份重要数据

### 每月维护任务
- [ ] 更新依赖包
- [ ] 审查代码质量
- [ ] 优化数据库（如适用）
- [ ] 检查存储空间

---

## 📦 依赖管理

### 前端依赖管理

#### 检查过时的依赖
```bash
npm outdated
```

#### 更新依赖
```bash
# 更新所有依赖
npm update

# 更新特定依赖
npm update package-name

# 安装最新版本
npm install package-name@latest
```

#### 安全审计
```bash
# 检查安全漏洞
npm audit

# 自动修复安全漏洞
npm audit fix

# 强制修复（可能破坏性更改）
npm audit fix --force
```

### 后端依赖管理

#### 检查过时的依赖
```bash
cd src-tauri
cargo outdated
```

#### 更新依赖
```bash
# 更新所有依赖
cargo update

# 更新特定依赖
cargo update package-name
```

#### 安全审计
```bash
# 安装 cargo-audit（如未安装）
cargo install cargo-audit

# 运行安全审计
cargo audit
```

---

## 📊 性能监控

### 前端性能监控

#### 使用浏览器开发者工具
```javascript
// 在应用中添加性能监控代码
console.time('operation')
// 执行操作
console.timeEnd('operation')

// 监控内存使用
console.log('Memory:', performance.memory)
```

#### 性能指标收集
```typescript
// 创建性能监控工具
export class PerformanceMonitor {
  static measurePageLoad() {
    const timing = performance.timing
    const pageLoadTime = timing.loadEventEnd - timing.navigationStart
    console.log(`Page load time: ${pageLoadTime}ms`)
  }

  static measureComponentRender(componentName: string) {
    const start = performance.now()
    return () => {
      const end = performance.now()
      console.log(`${componentName} render time: ${end - start}ms`)
    }
  }
}
```

### 后端性能监控

#### 添加性能日志
```rust
use std::time::Instant;

#[tauri::command]
async fn monitored_operation() -> Result<(), String> {
    let start = Instant::now();
    
    // 执行操作
    perform_task().await?;
    
    let duration = start.elapsed();
    println!("Operation took: {:?}", duration);
    
    Ok(())
}
```

#### 资源使用监控
```rust
use sysinfo::{System, SystemExt};

fn check_system_resources() {
    let mut sys = System::new_all();
    sys.refresh_all();
    
    println!("Total memory: {} KB", sys.total_memory());
    println!("Used memory: {} KB", sys.used_memory());
    println!("Total swap: {} KB", sys.total_swap());
    println!("Used swap: {} KB", sys.used_swap());
}
```

---

## 🚨 故障排除

### 常见问题及解决方案

#### 1. 应用无法启动

**症状**: 应用启动时崩溃或无响应

**解决方案**:
```bash
# 清理缓存和重建
npm run clean
npm run reinstall
npm run build
```

#### 2. 构建失败

**症状**: `npm run build` 或 `npm run tauri build` 失败

**解决方案**:
```bash
# 检查 TypeScript 错误
npm run type-check

# 检查 Rust 错误
cd src-tauri
cargo check

# 清理并重新构建
npm run clean
npm run build
```

#### 3. 性能问题

**症状**: 应用运行缓慢或卡顿

**解决方案**:
```typescript
// 1. 检查组件渲染性能
// 2. 使用虚拟滚动优化长列表
// 3. 添加加载状态和骨架屏
// 4. 优化大数据处理
```

#### 4. 内存泄漏

**症状**: 应用内存使用持续增长

**解决方案**:
```typescript
// 1. 检查事件监听器是否正确清理
onUnmounted(() => {
  window.removeEventListener('resize', handleResize)
})

// 2. 检查定时器是否正确清理
onUnmounted(() => {
  clearInterval(timerId)
})

// 3. 使用 Chrome DevTools Memory 面板分析
```

#### 5. 网络请求失败

**症状**: API 调用失败或超时

**解决方案**:
```typescript
// 1. 添加重试机制
async function fetchWithRetry(url: string, retries = 3) {
  for (let i = 0; i < retries; i++) {
    try {
      const response = await fetch(url)
      if (response.ok) return response
    } catch (error) {
      if (i === retries - 1) throw error
      await new Promise(resolve => setTimeout(resolve, 1000 * (i + 1)))
    }
  }
}

// 2. 添加超时处理
async function fetchWithTimeout(url: string, timeout = 5000) {
  const controller = new AbortController()
  const timeoutId = setTimeout(() => controller.abort(), timeout)
  
  try {
    const response = await fetch(url, { signal: controller.signal })
    clearTimeout(timeoutId)
    return response
  } catch (error) {
    clearTimeout(timeoutId)
    throw error
  }
}
```

### 日志分析

#### 前端日志收集
```typescript
// 创建日志收集器
export class Logger {
  private logs: Array<{ timestamp: number; level: string; message: string }> = []
  
  log(level: string, message: string) {
    const entry = {
      timestamp: Date.now(),
      level,
      message
    }
    this.logs.push(entry)
    console.log(`[${level.toUpperCase()}]`, message)
    
    // 持久化到本地存储
    localStorage.setItem('app_logs', JSON.stringify(this.logs))
  }
  
  error(message: string) {
    this.log('error', message)
  }
  
  warn(message: string) {
    this.log('warn', message)
  }
  
  info(message: string) {
    this.log('info', message)
  }
  
  getLogs(): Array<{ timestamp: number; level: string; message: string }> {
    return this.logs
  }
  
  clearLogs() {
    this.logs = []
    localStorage.removeItem('app_logs')
  }
}

export const logger = new Logger()
```

#### 后端日志配置
```rust
// 在 Cargo.toml 中添加日志依赖
// [dependencies]
// log = "0.4"
// env_logger = "0.10"

// 在 main.rs 中初始化日志
fn init_logging() {
    env_logger::Builder::from_default_env()
        .filter_level(log::LevelFilter::Info)
        .init();
}

// 使用日志
#[tauri::command]
async fn some_command() -> Result<(), String> {
    log::info!("Starting some_command");
    
    match perform_operation().await {
        Ok(result) => {
            log::info!("Operation completed successfully");
            Ok(result)
        }
        Err(error) => {
            log::error!("Operation failed: {:?}", error);
            Err(error.to_string())
        }
    }
}
```

---

## 🔒 安全维护

### 定期安全检查

#### 前端安全检查
```bash
# 运行安全审计
npm audit

# 检查依赖漏洞
npm audit --json

# 生成安全报告
npm audit --production
```

#### 后端安全检查
```bash
# 运行 Rust 安全审计
cd src-tauri
cargo audit

# 检查代码安全性
cargo clippy -- -W clippy::all
```

### 安全最佳实践

#### 1. 输入验证
```typescript
// 验证用户输入
function validateInput(input: string): boolean {
  // 检查长度
  if (input.length > 1000) return false
  
  // 检查特殊字符
  const dangerousChars = /<script|javascript:|onerror|onload/i
  if (dangerousChars.test(input)) return false
  
  return true
}
```

#### 2. 敏感数据保护
```typescript
// 不要在前端存储敏感信息
// 使用环境变量
const API_KEY = import.meta.env.VITE_API_KEY

// 加密存储（如必须）
import { encrypt, decrypt } from '@/utils/crypto'

// 加密存储
localStorage.setItem('encrypted_data', encrypt(sensitiveData))

// 解密读取
const data = decrypt(localStorage.getItem('encrypted_data'))
```

#### 3. 权限管理
```rust
// 在 tauri.conf.json 中配置最小权限
"tauri": {
  "allowlist": {
    "fs": {
      "all": false,
      "readFile": true,
      "writeFile": true,
      "scope": ["$APPDATA/*", "$DOCUMENT/*"]
    }
  }
}
```

---

## 💾 备份与恢复

### 数据备份策略

#### 配置备份
```bash
# 备份配置文件
cp -r src-tauri/tauri.conf.json backups/tauri.conf.json.backup
cp -r package.json backups/package.json.backup
```

#### 用户数据备份
```typescript
// 创建备份工具
export class BackupManager {
  static async createBackup() {
    const data = {
      settings: localStorage.getItem('app_settings'),
      logs: localStorage.getItem('app_logs'),
      cache: localStorage.getItem('app_cache')
    }
    
    const backup = JSON.stringify(data)
    const blob = new Blob([backup], { type: 'application/json' })
    const url = URL.createObjectURL(blob)
    
    const a = document.createElement('a')
    a.href = url
    a.download = `ofin-backup-${Date.now()}.json`
    a.click()
    
    URL.revokeObjectURL(url)
  }
  
  static async restoreBackup(file: File) {
    const text = await file.text()
    const data = JSON.parse(text)
    
    if (data.settings) {
      localStorage.setItem('app_settings', data.settings)
    }
    if (data.logs) {
      localStorage.setItem('app_logs', data.logs)
    }
    if (data.cache) {
      localStorage.setItem('app_cache', data.cache)
    }
  }
}
```

### 自动备份脚本
```bash
#!/bin/bash
# backup.sh - 自动备份脚本

BACKUP_DIR="./backups"
DATE=$(date +%Y%m%d_%H%M%S)
BACKUP_FILE="ofin-backup-$DATE.tar.gz"

# 创建备份目录
mkdir -p $BACKUP_DIR

# 备份重要文件
tar -czf $BACKUP_DIR/$BACKUP_FILE \
  src/ \
  src-tauri/src/ \
  package.json \
  tsconfig.json \
  vite.config.ts \
  tailwind.config.js

echo "Backup created: $BACKUP_DIR/$BACKUP_FILE"

# 删除 30 天前的备份
find $BACKUP_DIR -name "ofin-backup-*.tar.gz" -mtime +30 -delete
```

---

## 📝 版本管理

### 版本号规范
遵循语义化版本 (Semantic Versioning): `MAJOR.MINOR.PATCH`

- **MAJOR**: 不兼容的 API 更改
- **MINOR**: 向后兼容的功能新增
- **PATCH**: 向后兼容的问题修复

### 发布流程

#### 1. 更新版本号
```bash
# 更新 package.json
npm version patch  # 或 minor, major

# 更新 Cargo.toml
cd src-tauri
# 手动更新 version 字段
```

#### 2. 创建发布分支
```bash
git checkout -b release/v1.0.0
```

#### 3. 更新 CHANGELOG
```markdown
## [1.0.0] - 2024-01-01

### Added
- 新功能描述

### Changed
- 变更描述

### Fixed
- 修复描述

### Security
- 安全修复描述
```

#### 4. 构建和测试
```bash
npm run build
npm run test
npm run tauri build
```

#### 5. 创建 Git Tag
```bash
git tag -a v1.0.0 -m "Release version 1.0.0"
git push origin v1.0.0
```

---

## 📊 日志管理

### 日志级别
- **ERROR**: 错误信息
- **WARN**: 警告信息
- **INFO**: 一般信息
- **DEBUG**: 调试信息

### 日志轮转
```typescript
// 实现日志轮转
export class LogRotator {
  private maxLogSize = 1024 * 1024 // 1MB
  private maxLogFiles = 5
  
  checkAndRotate(logs: string[]): string[] {
    const logSize = JSON.stringify(logs).length
    
    if (logSize > this.maxLogSize) {
      // 保存旧日志
      const oldLogs = logs.slice(0, logs.length / 2)
      this.archiveLogs(oldLogs)
      
      // 保留新日志
      return logs.slice(logs.length / 2)
    }
    
    return logs
  }
  
  private archiveLogs(logs: any[]) {
    const timestamp = Date.now()
    const filename = `logs-${timestamp}.json`
    localStorage.setItem(filename, JSON.stringify(logs))
    
    // 清理旧日志文件
    this.cleanOldLogs()
  }
  
  private cleanOldLogs() {
    const keys = Object.keys(localStorage)
    const logFiles = keys.filter(key => key.startsWith('logs-'))
    
    if (logFiles.length > this.maxLogFiles) {
      logFiles
        .sort()
        .slice(0, logFiles.length - this.maxLogFiles)
        .forEach(key => localStorage.removeItem(key))
    }
  }
}
```

---

## 🔍 监控指标

### 关键性能指标 (KPI)

#### 前端指标
- **首次内容绘制 (FCP)**: < 1.5s
- **最大内容绘制 (LCP)**: < 2.5s
- **首次输入延迟 (FID)**: < 100ms
- **累积布局偏移 (CLS)**: < 0.1

#### 后端指标
- **API 响应时间**: < 500ms
- **错误率**: < 0.1%
- **CPU 使用率**: < 80%
- **内存使用率**: < 85%

### 监控工具
```typescript
// 性能监控工具
export class MetricsCollector {
  static collectMetrics() {
    const metrics = {
      timestamp: Date.now(),
      memory: performance.memory,
      timing: performance.timing,
      navigation: performance.navigation
    }
    
    // 发送到监控服务
    this.sendToMonitoringService(metrics)
  }
  
  private static sendToMonitoringService(metrics: any) {
    // 实现监控服务集成
    console.log('Metrics:', metrics)
  }
}

// 定期收集指标
setInterval(() => {
  MetricsCollector.collectMetrics()
}, 60000) // 每分钟
```

---

## 🚀 性能优化建议

### 前端优化
1. **代码分割**: 使用动态导入
2. **图片优化**: 使用 WebP 格式和懒加载
3. **缓存策略**: 实现合理的缓存机制
4. **减少重绘**: 优化 DOM 操作

### 后端优化
1. **异步处理**: 使用 Tokio 异步运行时
2. **连接池**: 复用数据库连接
3. **缓存结果**: 减少重复计算
4. **批量操作**: 合并多个小操作

---

## 📞 紧急联系

### 维护团队
- **技术负责人**: []
- **运维负责人**: []
- **安全负责人**: []

### 应急流程
1. 发现问题
2. 评估影响范围
3. 启动应急响应
4. 实施修复方案
5. 验证修复效果
6. 总结经验教训

---

## 📚 相关文档
- [技术栈文档](./TECH_STACK.md)
- [开发指南](./DEVELOPMENT_GUIDE.md)
- [功能需求规格说明书](./OFIN%20功能需求规格说明书.md)