<script setup lang="ts">
import { ref, computed } from 'vue'
import { Tool } from './tools/types'
import PasswordManager from './tools/PasswordManager.vue'
import TimestampConverter from './tools/TimestampConverter.vue'

// 工具数据
const tools: Tool[] = [
  {
    id: 'password-manager',
    name: '密码管理',
    description: '生成和管理安全密码',
    icon: '🔐'
  },
  {
    id: 'timestamp',
    name: '时间戳转换',
    description: '时间戳与日期格式转换',
    icon: '⏰'
  }
]



// 最近使用工具存储
const RECENT_TOOLS_KEY = 'recent-tools'
const MAX_RECENT_TOOLS = 10

// 搜索相关
const searchQuery = ref('')

// 计算属性：所有工具列表
const allTools = computed(() => {
  return tools
})
const selectedToolId = ref(allTools.value[0]?.id || '')

// 最近使用的工具ID列表，按使用时间倒序排列
const recentToolIds = ref<string[]>([])

// 从本地存储加载最近使用工具
const loadRecentTools = () => {
  try {
    const saved = localStorage.getItem(RECENT_TOOLS_KEY)
    if (saved) {
      recentToolIds.value = JSON.parse(saved)
    }
  } catch (error) {
    console.error('Failed to load recent tools:', error)
    recentToolIds.value = []
  }
}

// 保存最近使用工具到本地存储
const saveRecentTools = () => {
  try {
    localStorage.setItem(RECENT_TOOLS_KEY, JSON.stringify(recentToolIds.value))
  } catch (error) {
    console.error('Failed to save recent tools:', error)
  }
}

// 更新最近使用工具列表
const updateRecentTools = (toolId: string) => {
  // 移除已存在的工具ID
  const index = recentToolIds.value.indexOf(toolId)
  if (index > -1) {
    recentToolIds.value.splice(index, 1)
  }

  // 添加到列表开头
  recentToolIds.value.unshift(toolId)

  // 限制列表长度
  if (recentToolIds.value.length > MAX_RECENT_TOOLS) {
    recentToolIds.value = recentToolIds.value.slice(0, MAX_RECENT_TOOLS)
  }

  // 保存到本地存储
  saveRecentTools()
}

// 计算属性：搜索过滤后的工具
const filteredTools = computed(() => {
  if (!searchQuery.value.trim()) {
    return []
  }

  const query = searchQuery.value.toLowerCase()
  return allTools.value.filter(tool =>
    tool.name.toLowerCase().includes(query) ||
    tool.description.toLowerCase().includes(query)
  )
})

// 计算属性：是否显示搜索结果
const showSearchResults = computed(() => {
  return searchQuery.value.trim() !== '' && filteredTools.value.length > 0
})

// 计算属性：当前选中的工具
const selectedTool = computed(() => {
  const tool = allTools.value.find(t => t.id === selectedToolId.value)
  return tool || allTools.value[0]
})





// 加载最近使用工具
loadRecentTools()



// 切换工具
const selectTool = (toolId: string) => {
  selectedToolId.value = toolId
  searchQuery.value = ''
  updateRecentTools(toolId)
}

// 复制到剪贴板
const copyToClipboard = async (text: string) => {
  try {
    await navigator.clipboard.writeText(text)
    // 这里可以添加复制成功的提示
  } catch (error) {
    // 降级方案
    const textArea = document.createElement('textarea')
    textArea.value = text
    document.body.appendChild(textArea)
    textArea.select()
    document.execCommand('copy')
    document.body.removeChild(textArea)
  }
}
</script>

<template>
  <div class="devtoys-container">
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
            v-for="tool in allTools"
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

    <!-- 右侧内容区域 -->
    <main class="main-content">
      <!-- 单个工具视图 -->
      <div class="single-tool-view">
        <!-- 上部分：工具头部 -->
        <div class="tool-header-section">
          <header class="tool-header">
            <div class="tool-header-info">
              <h1 class="tool-title">
                <span class="tool-title-icon">{{ selectedTool.icon }}</span>
                {{ selectedTool.name }}
              </h1>
              <p class="tool-description">{{ selectedTool.description }}</p>
            </div>

          </header>
        </div>

        <!-- 下部分：工具内容 -->
        <div class="tool-content-section">
          <div class="tool-content">
          <!-- 密码管理工具 -->
          <PasswordManager
            :is-active="selectedToolId === 'password-manager'"
            @copy="copyToClipboard"
          />

          <!-- 时间戳转换工具 -->
          <TimestampConverter
            :is-active="selectedToolId === 'timestamp'"
            @copy="copyToClipboard"
          />

          <!-- 其他工具占位符 -->
          <div v-if="!['password-manager', 'timestamp'].includes(selectedToolId)" class="tool-panel">
            <div class="placeholder-content">
              <div class="placeholder-icon">🔧</div>
              <h2>工具开发中</h2>
              <p>该工具正在开发中，敬请期待！</p>
            </div>
          </div>
          </div>
        </div>
      </div>
    </main>
  </div>
</template>

<style scoped>
/* 全局样式 */
.devtoys-container {
  display: flex;
  height: 100vh;
  background-color: #f8fafc;
  font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, Oxygen, Ubuntu, Cantarell, sans-serif;
}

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

/* 主内容区域 */
.main-content {
  flex: 1;
  display: flex;
  flex-direction: column;
  overflow: hidden;
  background: #f8fafc;
}



/* 单个工具视图容器 */
.single-tool-view {
  display: flex;
  flex-direction: column;
  height: 100%;
}

/* 右侧上部分：工具头部 */
.tool-header-section {
  background: #ffffff;
  border-bottom: 1px solid #e2e8f0;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.05);
  flex-shrink: 0;
}

/* 工具头部 */
.tool-header {
  background: #ffffff;
  padding: 20px 24px;
  display: flex;
  justify-content: space-between;
  align-items: center;
}

.tool-header-info {
  display: flex;
  align-items: center;
  gap: 12px;
}

.tool-title {
  font-size: 24px;
  font-weight: 700;
  color: #333;
  margin: 0;
  display: flex;
  align-items: center;
  gap: 8px;
}

.tool-title-icon {
  font-size: 20px;
}

.tool-description {
  font-size: 14px;
  color: #666;
  margin: 0;
}

/* 右侧下部分：工具内容 */
.tool-content-section {
  flex: 1;
  overflow-y: auto;
  padding: 24px;
}

/* 工具内容区域 */
.tool-content {
  background: #f8fafc;
  height: 100%;
}
/* 工具面板 */
.tool-panel {
  background: #ffffff;
  border-radius: 10px;
  padding: 24px;
  box-shadow: 0 2px 10px rgba(0, 0, 0, 0.08);
  min-height: 100%;
  border: 1px solid #e2e8f0;
}

/* 工具操作按钮 */
.tool-actions {
  display: flex;
  gap: 10px;
  margin-bottom: 20px;
  flex-wrap: wrap;
}

.action-btn {
  background: #667eea;
  color: white;
  border: none;
  padding: 8px 16px;
  border-radius: 6px;
  font-size: 14px;
  font-weight: 500;
  cursor: pointer;
  transition: all 0.2s ease;
}

.action-btn:hover:not(:disabled) {
  background: #5a6fd8;
  transform: translateY(-1px);
  box-shadow: 0 2px 4px rgba(0, 0, 0, 0.1);
}

.action-btn:disabled {
  opacity: 0.6;
  cursor: not-allowed;
  transform: none;
}

/* 编辑器样式 */
.code-editor {
  width: 100%;
  padding: 12px;
  border: 1px solid #e2e8f0;
  border-radius: 6px;
  font-family: 'Monaco', 'Menlo', 'Ubuntu Mono', monospace;
  font-size: 13px;
  line-height: 1.5;
  resize: vertical;
  background: #fefefe;
  transition: border-color 0.2s ease;
  box-shadow: inset 0 1px 2px rgba(0, 0, 0, 0.03);
}

.code-editor:focus {
  outline: none;
  border-color: #667eea;
  background: white;
  box-shadow: 0 0 0 2px rgba(102, 126, 234, 0.1);
}

/* 错误信息 */
.error-message {
  background: #ffebee;
  color: #c62828;
  padding: 12px;
  border-radius: 6px;
  margin: 10px 0;
  font-size: 14px;
  border-left: 4px solid #c62828;
}

/* 占位符内容 */
.placeholder-content {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  height: 300px;
  color: #999;
  text-align: center;
}

.placeholder-icon {
  font-size: 48px;
  margin-bottom: 16px;
  opacity: 0.5;
}

.placeholder-content h2 {
  margin: 0 0 8px 0;
  color: #666;
  font-size: 20px;
}

.placeholder-content p {
  margin: 0;
  font-size: 14px;
}







/* 滚动条样式 */
::-webkit-scrollbar {
  width: 8px;
}

::-webkit-scrollbar-track {
  background: #f1f1f1;
}

::-webkit-scrollbar-thumb {
  background: #c1c1c1;
  border-radius: 4px;
}

::-webkit-scrollbar-thumb:hover {
  background: #a8a8a8;
}
</style>