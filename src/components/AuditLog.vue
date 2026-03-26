<!-- 实时审计日志组件 -->
<!-- 
  功能：
  - 实时显示系统事件和操作日志
  - 支持不同级别的日志（正常、警告、拦截）
  - 自动滚动功能
  - 模拟实时日志更新
-->
<template>
  <div class="h-full flex flex-col">
    <div class="p-4 border-b border-gray-200 dark:border-gray-700">
      <h2 class="text-lg font-semibold">实时审计日志</h2>
      <div class="flex items-center space-x-2 mt-2">
        <div class="flex items-center space-x-1">
          <div class="w-2 h-2 rounded-full bg-green-500"></div>
          <span class="text-xs">正常</span>
        </div>
        <div class="flex items-center space-x-1">
          <div class="w-2 h-2 rounded-full bg-yellow-500"></div>
          <span class="text-xs">警告</span>
        </div>
        <div class="flex items-center space-x-1">
          <div class="w-2 h-2 rounded-full bg-red-500"></div>
          <span class="text-xs">拦截</span>
        </div>
      </div>
    </div>

    <div class="flex-1 overflow-y-auto p-4 space-y-3" ref="logContainer">
      <div 
        v-for="log in auditLogs" 
        :key="log.id"
        :class="[
          'p-3 rounded-lg border-l-4 text-sm',
          log.level === 'info' ? 'border-l-green-500 bg-green-50 dark:bg-green-900/20' :
          log.level === 'warning' ? 'border-l-yellow-500 bg-yellow-50 dark:bg-yellow-900/20' :
          'border-l-red-500 bg-red-50 dark:bg-red-900/20'
        ]"
      >
        <div class="flex justify-between items-start mb-1">
          <span class="font-medium">{{ log.title }}</span>
          <span class="text-xs text-gray-500">{{ formatTime(log.timestamp) }}</span>
        </div>
        <p class="text-gray-700 dark:text-gray-300">{{ log.message }}</p>
        <div v-if="log.details" class="mt-1 text-xs text-gray-500">
          {{ log.details }}
        </div>
      </div>
    </div>

    <!-- 自动滚动开关 -->
    <div class="p-3 border-t border-gray-200 dark:border-gray-700">
      <label class="flex items-center space-x-2 text-sm">
        <input 
          v-model="autoScroll" 
          type="checkbox" 
          class="rounded"
        >
        <span>自动滚动</span>
      </label>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted, watch, nextTick, onUnmounted } from 'vue'

/** 审计日志接口定义 */
interface AuditLog {
  id: string
  timestamp: Date
  level: 'info' | 'warning' | 'error'
  title: string
  message: string
  details?: string
}

// 响应式状态
const autoScroll = ref(true)
const logContainer = ref<HTMLElement | null>(null)
const auditLogs = ref<AuditLog[]>([
  {
    id: '1',
    timestamp: new Date(Date.now() - 10000),
    level: 'info',
    title: '技能调用成功',
    message: '图像分类器执行完成',
    details: '耗时: 2.3s, 消耗: 2.5 OCU'
  },
  {
    id: '2',
    timestamp: new Date(Date.now() - 30000),
    level: 'warning',
    title: '网络延迟警告',
    message: '与节点 node-002 的连接延迟较高',
    details: '延迟: 45ms, 阈值: 30ms'
  },
  {
    id: '3',
    timestamp: new Date(Date.now() - 60000),
    level: 'error',
    title: '合规检查拦截',
    message: '检测到不合规的模型访问请求',
    details: '法律依据: GDPR Article 9'
  },
  {
    id: '4',
    timestamp: new Date(Date.now() - 120000),
    level: 'info',
    title: '算力任务完成',
    message: '远程计算任务执行成功',
    details: '节点: node-001, 收益: 1.2 OCU'
  }
])

/** 格式化时间显示 */
const formatTime = (timestamp: Date) => {
  const now = new Date()
  const diff = now.getTime() - timestamp.getTime()
  
  if (diff < 60000) return '刚刚'
  if (diff < 3600000) return `${Math.floor(diff / 60000)}分钟前`
  if (diff < 86400000) return `${Math.floor(diff / 3600000)}小时前`
  return timestamp.toLocaleTimeString()
}

/** 模拟实时日志更新 */
const simulateLogUpdates = () => {
  const levels: ('info' | 'warning' | 'error')[] = ['info', 'warning', 'error']
  const messages = [
    '新的技能安装完成',
    '检测到潜在的安全威胁',
    '联邦学习任务开始',
    '算力资源分配成功',
    '网络连接状态变化'
  ]
  
  return setInterval(() => {
    if (Math.random() > 0.7) {
      auditLogs.value.unshift({
        id: Date.now().toString(),
        timestamp: new Date(),
        level: levels[Math.floor(Math.random() * levels.length)],
        title: `事件 ${auditLogs.value.length + 1}`,
        message: messages[Math.floor(Math.random() * messages.length)],
        details: Math.random() > 0.5 ? '自动生成测试日志' : undefined
      })
      
      // 只保留最近 50 条日志
      if (auditLogs.value.length > 50) {
        auditLogs.value = auditLogs.value.slice(0, 50)
      }
    }
  }, 5000)
}

let updateInterval: number | null = null

/** 组件挂载时启动日志更新 */
onMounted(() => {
  updateInterval = simulateLogUpdates()
})

/** 组件卸载时清理定时器 */
onUnmounted(() => {
  if (updateInterval !== null) {
    clearInterval(updateInterval)
  }
})

/** 自动滚动功能 */
watch(auditLogs, () => {
  if (autoScroll.value && logContainer.value) {
    nextTick(() => {
      logContainer.value!.scrollTop = 0
    })
  }
}, { deep: true })
</script>