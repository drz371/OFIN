<!-- 技能市场浏览器组件 -->
<!-- 
  功能：
  - 技能搜索和过滤
  - 标签分类筛选
  - 技能安装/卸载管理
  - 技能信息展示（名称、描述、标签、OCU 成本）
-->
<template>
  <div class="p-4">
    <h2 class="text-lg font-semibold mb-4">技能市场</h2>
    
    <!-- 搜索栏 -->
    <div class="mb-4">
      <input 
        v-model="searchQuery"
        type="text"
        placeholder="搜索技能..."
        class="input-field"
      />
    </div>
    
    <!-- 标签过滤器 -->
    <div class="flex flex-wrap gap-2 mb-4">
      <button 
        v-for="tag in availableTags" 
        :key="tag"
        @click="toggleTag(tag)"
        :class="[
          'px-3 py-1 rounded-full text-sm transition-colors',
          selectedTags.includes(tag) 
            ? 'bg-ofin-primary text-white' 
            : 'bg-gray-200 dark:bg-gray-700 text-gray-700 dark:text-gray-300'
        ]"
        :title="`按 ${tag} 标签筛选`"
      >
        {{ tag }}
      </button>
    </div>
    
    <!-- 技能列表 -->
    <div class="space-y-3">
      <div 
        v-for="skill in filteredSkills" 
        :key="skill.id"
        class="card cursor-pointer hover:shadow-lg transition-shadow"
        @click="selectSkill(skill)"
        :title="`查看 ${skill.name} 详情`"
      >
        <!-- 技能标题和安装状态 -->
        <div class="flex justify-between items-start mb-2">
          <h3 class="font-medium">{{ skill.name }}</h3>
          <span 
            v-if="skill.installed"
            class="px-2 py-1 bg-ofin-secondary text-white text-xs rounded-full"
            title="此技能已安装"
          >
            已安装
          </span>
        </div>
        
        <!-- 技能描述 -->
        <p class="text-sm text-gray-600 dark:text-gray-400 mb-2">{{ skill.description }}</p>
        
        <!-- 技能标签 -->
        <div class="flex flex-wrap gap-1 mb-3">
          <span 
            v-for="tag in skill.tags" 
            :key="tag"
            class="px-2 py-1 bg-gray-100 dark:bg-gray-700 text-xs rounded"
            :title="`${tag} 标签`"
          >
            {{ tag }}
          </span>
        </div>
        
        <!-- 技能成本和操作按钮 -->
        <div class="flex justify-between items-center">
          <span class="text-sm text-ofin-accent" title="每次执行消耗的 OCU">{{ skill.ocuCost }} OCU/次</span>
          <div class="flex space-x-2">
            <button 
              v-if="!skill.installed"
              @click.stop="installSkill(skill)"
              class="btn-primary text-xs px-3 py-1"
              title="安装此技能"
            >
              安装
            </button>
            <button 
              v-else
              @click.stop="uninstallSkill(skill)"
              class="btn-secondary text-xs px-3 py-1"
              title="卸载此技能"
            >
              卸载
            </button>
          </div>
        </div>
      </div>
    </div>
    
    <!-- 空状态/加载状态 -->
    <div v-if="filteredSkills.length === 0" class="text-center py-8 text-gray-500">
      {{ searchQuery ? '未找到匹配的技能' : '暂无可用技能' }}
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed } from 'vue'
import { invoke } from '@tauri-apps/api/tauri'

interface Skill {
  id: string
  name: string
  description: string
  tags: string[]
  ocuCost: number
  installed: boolean
  hash: string
}

const searchQuery = ref('')
const selectedTags = ref<string[]>([])
const skills = ref<Skill[]>([
  {
    id: '1',
    name: '图像分类器',
    description: '使用 ResNet-50 进行图像分类',
    tags: ['AI', '图像处理', '推理'],
    ocuCost: 2.5,
    installed: true,
    hash: 'Qm123...'
  },
  {
    id: '2',
    name: '文本摘要',
    description: '基于 BERT 的文本摘要工具',
    tags: ['NLP', '文本处理'],
    ocuCost: 1.8,
    installed: false,
    hash: 'Qm456...'
  },
  {
    id: '3',
    name: '数据清洗',
    description: '自动化数据清洗和预处理',
    tags: ['数据处理', 'ETL'],
    ocuCost: 0.5,
    installed: false,
    hash: 'Qm789...'
  }
])

const availableTags = computed(() => {
  const allTags = skills.value.flatMap(skill => skill.tags)
  return [...new Set(allTags)]
})

const filteredSkills = computed(() => {
  return skills.value.filter(skill => {
    const matchesSearch = skill.name.toLowerCase().includes(searchQuery.value.toLowerCase()) ||
                         skill.description.toLowerCase().includes(searchQuery.value.toLowerCase())
    
    const matchesTags = selectedTags.value.length === 0 || 
                       selectedTags.value.some(tag => skill.tags.includes(tag))
    
    return matchesSearch && matchesTags
  })
})

const toggleTag = (tag: string) => {
  const index = selectedTags.value.indexOf(tag)
  if (index > -1) {
    selectedTags.value.splice(index, 1)
  } else {
    selectedTags.value.push(tag)
  }
}

const selectSkill = (skill: Skill) => {
  console.log('Selected skill:', skill)
}

const installSkill = async (skill: Skill) => {
  try {
    await invoke('install_skill', { skillHash: skill.hash })
    skill.installed = true
  } catch (error) {
    console.error('Failed to install skill:', error)
  }
}

const uninstallSkill = async (skill: Skill) => {
  try {
    await invoke('uninstall_skill', { skillHash: skill.hash })
    skill.installed = false
  } catch (error) {
    console.error('Failed to uninstall skill:', error)
  }
}
</script>