<template>
  <div class="h-full flex flex-col">
    <!-- Tab Navigation -->
    <div class="border-b border-gray-200 dark:border-gray-700 bg-white dark:bg-gray-800">
      <nav class="flex space-x-8 px-6">
        <button
          v-for="tab in tabs"
          :key="tab.id"
          @click="activeTab = tab.id"
          :class="[
            'py-4 px-1 border-b-2 font-medium text-sm transition-colors',
            activeTab === tab.id
              ? 'border-ofin-primary text-ofin-primary'
              : 'border-transparent text-gray-500 hover:text-gray-700 dark:hover:text-gray-300'
          ]"
        >
          {{ tab.name }}
        </button>
      </nav>
    </div>

    <!-- Tab Content -->
    <div class="flex-1 overflow-y-auto p-6">
      <TaskFlowView v-if="activeTab === 'task-flow'" />
      <ModelServiceView v-else-if="activeTab === 'model-service'" />
      <ComputeMonitoringView v-else-if="activeTab === 'compute-monitoring'" />
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import TaskFlowView from './TaskFlowView.vue'
import ModelServiceView from './ModelServiceView.vue'
import ComputeMonitoringView from './ComputeMonitoringView.vue'

interface Tab {
  id: string
  name: string
}

const tabs: Tab[] = [
  { id: 'task-flow', name: '任务流' },
  { id: 'model-service', name: '模型服务' },
  { id: 'compute-monitoring', name: '算力监控' }
]

const activeTab = ref<string>('compute-monitoring')
</script>