<script setup lang="ts">
import { ref, computed } from 'vue'
import { Tool } from './tools/types'
import PasswordManager from './tools/PasswordManager.vue'
import TimestampConverter from './tools/TimestampConverter.vue'
import Welcome from './components/Welcome.vue'
import Sidebar from './components/Sidebar.vue'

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


// 计算属性：所有工具列表
const allTools = computed(() => {
  return tools
})
const selectedToolId = ref('')

// 计算属性：当前选中的工具
const selectedTool = computed(() => {
  return allTools.value.find(t => t.id === selectedToolId.value)
})

// 切换工具
const selectTool = (toolId: string) => {
  selectedToolId.value = toolId
}
</script>

<template>
  <div class="devtoys-container">
    <!-- 左侧工具面板 -->
    <Sidebar :tools="tools" :selected-tool-id="selectedToolId" @select-tool="selectTool" />

    <!-- 右侧内容区域 -->
    <main class="main-content">
      <!-- 单个工具视图 -->
      <div class="single-tool-view">
        <!-- 上部分：工具头部 -->
        <div class="tool-header-section" v-if="selectedTool">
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
            <!-- 欢迎页面 -->
            <Welcome v-if="!selectedToolId" />

            <!-- 密码管理工具 -->
            <PasswordManager :is-active="selectedToolId === 'password-manager'" />

            <!-- 时间戳转换工具 -->
            <TimestampConverter :is-active="selectedToolId === 'timestamp'" />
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