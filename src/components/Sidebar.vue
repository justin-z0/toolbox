<script setup lang="ts">
import { ref, computed } from 'vue'
import { Tool } from '../tools/types'

const props = defineProps<{
  tools: Tool[]
  selectedToolId: string
}>()

const emit = defineEmits<{
  (e: 'select-tool', toolId: string): void
}>()

// 搜索相关
const searchQuery = ref('')

// 计算属性：搜索过滤后的工具
const filteredTools = computed(() => {
  if (!searchQuery.value.trim()) {
    return []
  }

  const query = searchQuery.value.toLowerCase()
  return props.tools.filter(tool =>
    tool.name.toLowerCase().includes(query) ||
    tool.description.toLowerCase().includes(query)
  )
})

// 计算属性：是否显示搜索结果
const showSearchResults = computed(() => {
  return searchQuery.value.trim() !== '' && filteredTools.value.length > 0
})

// 切换工具
const selectTool = (toolId: string) => {
  emit('select-tool', toolId)
  searchQuery.value = ''
}
</script>

<template>
  <!-- 左侧工具面板 -->
  <aside class="sidebar">
    <!-- 上部分：搜索框 -->
    <div class="sidebar-top">
      <div class="search-section">
        <div class="search-box">
          <span class="search-icon">🔍</span>
          <input
            type="text"
            v-model="searchQuery"
            placeholder="搜索工具..."
            class="search-input"
          />
          <button
            v-if="searchQuery"
            @click="searchQuery = ''"
            class="clear-btn"
          >
            ×
          </button>
        </div>

        <!-- 搜索结果 -->
        <div v-if="showSearchResults" class="search-results">
          <div
            v-for="tool in filteredTools"
            :key="tool.id"
            @click="selectTool(tool.id)"
            class="search-result-item"
          >
            <span class="tool-icon">{{ tool.icon }}</span>
            <div class="tool-info">
              <div class="tool-name">{{ tool.name }}</div>
              <div class="tool-description">{{ tool.description }}</div>
            </div>
          </div>
        </div>
      </div>
    </div>

    <!-- 下部分：工具列表 -->
    <div class="sidebar-bottom">
      <nav class="tool-nav">
        <div
          v-for="tool in tools"
          :key="tool.id"
          @click="selectTool(tool.id)"
          :class="['tool-item', { active: tool.id === selectedToolId }]"
        >
          <span class="tool-icon">{{ tool.icon }}</span>
          <div class="tool-info">
            <div class="tool-name">{{ tool.name }}</div>
            <div class="tool-description">{{ tool.description }}</div>
          </div>
        </div>
      </nav>
    </div>
  </aside>
</template>

<style scoped>
/* 左侧边栏 */
.sidebar {
  width: 300px;
  background: #ffffff;
  border-right: 1px solid #e2e8f0;
  display: flex;
  flex-direction: column;
  overflow: hidden;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.1);
}

/* 搜索区域 */
.search-section {
  padding: 16px;
  position: relative;
}

.search-box {
  display: flex;
  align-items: center;
  background: #ffffff;
  border: 1px solid #e2e8f0;
  border-radius: 8px;
  padding: 0 12px;
  transition: all 0.2s ease;
  box-shadow: 0 1px 2px rgba(0, 0, 0, 0.05);
}

.search-box:focus-within {
  border-color: #667eea;
  background: white;
  box-shadow: 0 0 0 2px rgba(102, 126, 234, 0.1);
}

.search-icon {
  color: #666;
  margin-right: 8px;
}

.search-input {
  flex: 1;
  border: none;
  background: transparent;
  padding: 10px 0;
  font-size: 14px;
  outline: none;
}

.clear-btn {
  background: none;
  border: none;
  color: #666;
  font-size: 18px;
  cursor: pointer;
  padding: 0;
  width: 20px;
  height: 20px;
  display: flex;
  align-items: center;
  justify-content: center;
}

.clear-btn:hover {
  color: #333;
}

/* 搜索结果 */
.search-results {
  position: absolute;
  top: 72px;
  left: 16px;
  right: 16px;
  background: white;
  border: 1px solid #e0e0e0;
  border-radius: 8px;
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.1);
  z-index: 100;
  max-height: 300px;
  overflow-y: auto;
}

.search-result-item {
  display: flex;
  align-items: center;
  padding: 12px;
  cursor: pointer;
  border-bottom: 1px solid #f0f0f0;
  transition: background-color 0.2s ease;
}

.search-result-item:last-child {
  border-bottom: none;
}

.search-result-item:hover {
  background-color: #f8f9fa;
}

/* 左侧上部分：搜索区 */
.sidebar-top {
  background: #fafbfc;
  border-bottom: 1px solid #e2e8f0;
}

/* 左侧下部分：工具列表 */
.sidebar-bottom {
  flex: 1;
  overflow-y: auto;
}

/* 工具导航 */
.tool-nav {
  padding: 8px 0;
}

.tool-item {
  display: flex;
  align-items: flex-start;
  padding: 10px 16px 10px 32px;
  cursor: pointer;
  transition: all 0.2s ease;
  border-left: 3px solid transparent;
}

.tool-item:hover {
  background-color: #f8f9fa;
}

.tool-item.active {
  background-color: #e3f2fd;
  border-left-color: #667eea;
}

.tool-icon {
  font-size: 16px;
  margin-right: 10px;
  margin-top: 2px;
  flex-shrink: 0;
}

.tool-info {
  flex: 1;
  min-width: 0;
}

.tool-name {
  font-size: 14px;
  font-weight: 500;
  color: #333;
  margin-bottom: 2px;
}

.tool-description {
  font-size: 12px;
  color: #666;
  line-height: 1.3;
}
</style>