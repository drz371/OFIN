<!-- OFIN Dashboard 主应用组件 -->
<!-- 
  功能：
  - 三栏式布局：技能市场 | 主视图 | 审计日志
  - 系统状态显示：网络连接、Token 余额、OCU 产出速率
  - 主题切换：暗黑/亮色模式
  - 算力发布开关：向 Orchestrator 注册本机为算力节点
-->
<template>
  <div class="min-h-screen bg-gray-50 dark:bg-gray-900 transition-colors duration-200">
    <!-- 顶部状态栏 -->
    <header class="bg-white dark:bg-gray-800 shadow-sm border-b border-gray-200 dark:border-gray-700">
      <div class="px-4 py-3 flex justify-between items-center">
        <!-- 左侧：标题和系统状态 -->
        <div class="flex items-center space-x-4">
          <h1 class="text-xl font-bold text-ofin-primary">OFIN Dashboard</h1>
          <div class="flex items-center space-x-4 text-sm">
            <!-- 网络连接状态指示器 -->
            <div class="flex items-center space-x-2">
              <div class="w-2 h-2 rounded-full bg-green-500 animate-pulse"></div>
              <span>网络连接</span>
            </div>
            <!-- Token 余额显示 -->
            <div>Token: {{ systemStatus.tokenBalance }}</div>
            <!-- OCU 产出速率显示 -->
            <div>OCU/秒: {{ systemStatus.ocuRate }}</div>
          </div>
        </div>
        
        <!-- 右侧：控制按钮 -->
        <div class="flex items-center space-x-4">
          <!-- 主题切换按钮 -->
          <button 
            @click="toggleTheme"
            class="p-2 rounded-lg bg-gray-200 dark:bg-gray-700 hover:bg-gray-300 dark:hover:bg-gray-600 transition-colors"
            title="切换主题"
          >
            {{ isDark ? '☀️' : '🌙' }}
          </button>
          
          <!-- 算力发布开关 -->
          <div class="flex items-center space-x-2">
            <span class="text-sm">发布算力</span>
            <button 
              @click="toggleComputeProvider"
              :class="[
                'relative inline-flex h-6 w-11 items-center rounded-full transition-colors',
                isComputeProvider ? 'bg-ofin-primary' : 'bg-gray-300'
              ]"
              title="切换算力发布状态"
            >
              <span 
                :class="[
                  'inline-block h-4 w-4 transform rounded-full bg-white transition-transform',
                  isComputeProvider ? 'translate-x-6' : 'translate-x-1'
                ]"
              />
            </button>
          </div>
        </div>
      </div>
    </header>

    <!-- 主内容区域：三栏布局 -->
    <div class="flex h-[calc(100vh-64px)]">
      <!-- 左侧边栏：技能市场浏览器 -->
      <div class="w-80 border-r border-gray-200 dark:border-gray-700 bg-white dark:bg-gray-800 overflow-y-auto">
        <SkillMarketBrowser />
      </div>

      <!-- 中间区域：主视图（任务流、模型服务、算力监控） -->
      <div class="flex-1 overflow-y-auto">
        <MainView />
      </div>

      <!-- 右侧边栏：实时审计日志 -->
      <div class="w-96 border-l border-gray-200 dark:border-gray-700 bg-white dark:bg-gray-800 overflow-y-auto">
        <AuditLog />
      </div>
    </div>
  </div>
</template>

<!-- 主应用组件脚本 -->
<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { invoke } from '@tauri-apps/api/tauri'
import SkillMarketBrowser from './components/SkillMarketBrowser.vue'
import MainView from './components/MainView.vue'
import AuditLog from './components/AuditLog.vue'

// 系统状态接口定义
interface SystemStatus {
  networkConnected: boolean  // 网络连接状态
  tokenBalance: number       // Token 余额
  ocuRate: number           // OCU 产出速率
}

// 响应式状态
const isDark = ref(false)                    // 暗黑模式状态
const isComputeProvider = ref(false)         // 算力发布状态
const systemStatus = ref<SystemStatus>({     // 系统状态
  networkConnected: true,
  tokenBalance: 1250.5,
  ocuRate: 0.85
})

/** 切换主题模式 */
const toggleTheme = () => {
  isDark.value = !isDark.value
  document.documentElement.classList.toggle('dark', isDark.value)
}

/** 切换算力发布状态 */
const toggleComputeProvider = async () => {
  try {
    if (isComputeProvider.value) {
      await invoke('unregister_compute_provider')
      isComputeProvider.value = false
    } else {
      await invoke('register_compute_provider')
      isComputeProvider.value = true
    }
  } catch (error) {
    console.error('Failed to toggle compute provider:', error)
  }
}

/** 更新系统状态 */
const updateSystemStatus = async () => {
  try {
    // 通过 Tauri IPC 调用后端获取系统状态
    const status = await invoke<SystemStatus>('get_system_status')
    systemStatus.value = status
  } catch (error) {
    console.error('Failed to get system status:', error)
  }
}

// 组件挂载时初始化
onMounted(() => {
  // 根据系统偏好初始化主题
  isDark.value = window.matchMedia('(prefers-color-scheme: dark)').matches
  document.documentElement.classList.toggle('dark', isDark.value)
  
  // 启动状态更新定时器（每5秒更新一次）
  updateSystemStatus()
  setInterval(updateSystemStatus, 5000)
})
</script>