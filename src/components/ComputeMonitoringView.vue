<!-- 算力监控视图组件 -->
<!-- 
  功能：
  - CPU/GPU 使用率实时图表显示
  - 附近算力提供者列表展示
  - 资源统计信息面板
  - 动态刷新和数据更新
-->
<template>
  <div class="space-y-6">
    <!-- 资源使用率图表 -->
    <div class="grid grid-cols-1 lg:grid-cols-2 gap-6">
      <!-- CPU 使用率图表 -->
      <div class="card">
        <h3 class="text-lg font-semibold mb-4">CPU 使用率</h3>
        <Line 
          :data="cpuUsageData" 
          :options="chartOptions"
          class="h-64"
        />
      </div>

      <!-- GPU 使用率图表 -->
      <div class="card">
        <h3 class="text-lg font-semibold mb-4">GPU 使用率</h3>
        <Line 
          :data="gpuUsageData" 
          :options="chartOptions"
          class="h-64"
        />
      </div>
    </div>

    <!-- 附近算力提供者列表 -->
    <div class="card">
      <div class="flex justify-between items-center mb-4">
        <h3 class="text-lg font-semibold">附近算力提供者</h3>
        <button 
          @click="refreshProviders"
          class="btn-primary text-sm"
          :disabled="refreshing"
          title="刷新算力提供者列表"
        >
          {{ refreshing ? '刷新中...' : '刷新' }}
        </button>
      </div>

      <div class="space-y-3">
        <div 
          v-for="provider in computeProviders" 
          :key="provider.id"
          class="flex items-center justify-between p-3 border border-gray-200 dark:border-gray-600 rounded-lg"
          :title="`节点 ${provider.id} - 延迟: ${provider.latency}ms`"
        >
          <div class="flex items-center space-x-3">
            <!-- 延迟状态指示器 -->
            <div class="w-3 h-3 rounded-full" :class="getLatencyColor(provider.latency)" :title="`延迟: ${provider.latency}ms`"></div>
            <div>
              <div class="font-medium">{{ provider.id }}</div>
              <div class="text-sm text-gray-500">可用 OCU: {{ provider.availableOcu }}</div>
            </div>
          </div>
          
          <!-- 价格和延迟信息 -->
          <div class="text-right">
            <div class="font-semibold text-ofin-accent" title="每小时 OCU 价格">{{ provider.price }} OCU/小时</div>
            <div class="text-sm text-gray-500">延迟: {{ provider.latency }}ms</div>
          </div>
        </div>
      </div>

      <!-- 空状态 -->
      <div v-if="computeProviders.length === 0" class="text-center py-8 text-gray-500">
        未找到附近的算力提供者
      </div>
    </div>

    <!-- 资源统计信息面板 -->
    <div class="grid grid-cols-1 md:grid-cols-3 gap-4">
      <div class="card text-center" title="当前 CPU 使用率">
        <div class="text-2xl font-bold text-ofin-primary">{{ currentCpuUsage }}%</div>
        <div class="text-sm text-gray-500">当前 CPU 使用率</div>
      </div>
      
      <div class="card text-center" title="当前 GPU 使用率">
        <div class="text-2xl font-bold text-ofin-secondary">{{ currentGpuUsage }}%</div>
        <div class="text-sm text-gray-500">当前 GPU 使用率</div>
      </div>
      
      <div class="card text-center" title="累计 OCU 收益">
        <div class="text-2xl font-bold text-ofin-accent">{{ totalOcuEarned }}</div>
        <div class="text-sm text-gray-500">累计 OCU 收益</div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted, computed } from 'vue'
import { invoke } from '@tauri-apps/api/tauri'
import { Line } from 'vue-chartjs'
import {
  Chart as ChartJS,
  CategoryScale,
  LinearScale,
  PointElement,
  LineElement,
  Title,
  Tooltip,
  Legend
} from 'chart.js'

ChartJS.register(
  CategoryScale,
  LinearScale,
  PointElement,
  LineElement,
  Title,
  Tooltip,
  Legend
)

interface ComputeProvider {
  id: string
  availableOcu: number
  price: number
  latency: number
}

const refreshing = ref(false)
const currentCpuUsage = ref(0)
const currentGpuUsage = ref(0)
const totalOcuEarned = ref(0)
const cpuUsageHistory = ref<number[]>(Array.from({ length: 30 }, () => Math.random() * 100))
const gpuUsageHistory = ref<number[]>(Array.from({ length: 30 }, () => Math.random() * 100))

const computeProviders = ref<ComputeProvider[]>([
  { id: 'node-001', availableOcu: 15.2, price: 0.8, latency: 12 },
  { id: 'node-002', availableOcu: 8.7, price: 0.6, latency: 25 },
  { id: 'node-003', availableOcu: 22.1, price: 1.2, latency: 8 },
])

const cpuUsageData = computed(() => ({
  labels: Array.from({ length: 30 }, (_, i) => `${i}s`),
  datasets: [
    {
      label: 'CPU 使用率',
      data: cpuUsageHistory.value,
      borderColor: '#3B82F6',
      backgroundColor: 'rgba(59, 130, 246, 0.1)',
      tension: 0.4,
    }
  ]
}))

const gpuUsageData = computed(() => ({
  labels: Array.from({ length: 30 }, (_, i) => `${i}s`),
  datasets: [
    {
      label: 'GPU 使用率',
      data: gpuUsageHistory.value,
      borderColor: '#10B981',
      backgroundColor: 'rgba(16, 185, 129, 0.1)',
      tension: 0.4,
    }
  ]
}))

const chartOptions = {
  responsive: true,
  maintainAspectRatio: false,
  plugins: {
    legend: {
      display: false
    }
  },
  scales: {
    y: {
      beginAtZero: true,
      max: 100,
      ticks: {
        callback: function(value: any) {
          return value + '%'
        }
      }
    }
  }
}

const getLatencyColor = (latency: number) => {
  if (latency < 10) {
    return 'bg-green-500'
  }
  if (latency < 20) {
    return 'bg-yellow-500'
  }
  return 'bg-red-500'
}

const refreshProviders = async () => {
  refreshing.value = true
  try {
    const providers = await invoke<ComputeProvider[]>('get_compute_providers')
    computeProviders.value = providers
  } catch (error) {
    console.error('Failed to refresh providers:', error)
  } finally {
    refreshing.value = false
  }
}

const updateUsageStats = async () => {
  try {
    const stats = await invoke<{ cpu: number; gpu: number; earned: number }>('get_usage_stats')
    currentCpuUsage.value = stats.cpu
    currentGpuUsage.value = stats.gpu
    totalOcuEarned.value = stats.earned
    
    cpuUsageHistory.value.shift()
    cpuUsageHistory.value.push(stats.cpu)
    gpuUsageHistory.value.shift()
    gpuUsageHistory.value.push(stats.gpu)
  } catch (error) {
    console.error('Failed to update usage stats:', error)
  }
}

onMounted(() => {
  updateUsageStats()
  setInterval(updateUsageStats, 2000)
})
</script>