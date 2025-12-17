<script setup lang="ts">
import { ref, computed } from 'vue'

// 工具分类接口
interface ToolCategory {
  id: string
  name: string
  icon: string
  tools: Tool[]
}

// 工具接口
interface Tool {
  id: string
  name: string
  description: string
  icon: string
  categoryId: string
}

// 工具分类数据
const toolCategories: ToolCategory[] = [
  {
    id: 'all-tools',
    name: '全部工具',
    icon: '📦',
    tools: [] // 会在初始化时动态填充
  },
  {
    id: 'converters',
    name: '转换器',
    icon: '🔄',
    tools: [
      {
        id: 'json-yaml',
        name: 'JSON ↔ YAML',
        description: '在 JSON 和 YAML 格式之间转换',
        icon: '📋',
        categoryId: 'converters'
      },
      {
        id: 'base64',
        name: 'Base64 编解码',
        description: 'Base64 编码和解码工具',
        icon: '🔤',
        categoryId: 'converters'
      },
      {
        id: 'timestamp',
        name: '时间戳转换',
        description: '时间戳与日期格式转换',
        icon: '⏰',
        categoryId: 'converters'
      },
      {
        id: 'number-base',
        name: '进制转换',
        description: '不同进制之间的转换',
        icon: '🔢',
        categoryId: 'converters'
      }
    ]
  },
  {
    id: 'formatters',
    name: '格式化器',
    icon: '📝',
    tools: [
      {
        id: 'json-formatter',
        name: 'JSON 格式化',
        description: '格式化和压缩 JSON 字符串',
        icon: '🔣',
        categoryId: 'formatters'
      },
      {
        id: 'xml-formatter',
        name: 'XML 格式化',
        description: '格式化和压缩 XML 字符串',
        icon: '📄',
        categoryId: 'formatters'
      },
      {
        id: 'sql-formatter',
        name: 'SQL 格式化',
        description: '格式化 SQL 查询语句',
        icon: '🗄️',
        categoryId: 'formatters'
      }
    ]
  },
  {
    id: 'generators',
    name: '生成器',
    icon: '✨',
    tools: [
      {
        id: 'uuid-generator',
        name: 'UUID 生成',
        description: '生成唯一标识符',
        icon: '🔖',
        categoryId: 'generators'
      },
      {
        id: 'password-generator',
        name: '密码生成',
        description: '生成安全密码',
        icon: '🔐',
        categoryId: 'generators'
      },
      {
        id: 'hash-generator',
        name: '哈希生成',
        description: '生成各种哈希值',
        icon: '🔒',
        categoryId: 'generators'
      }
    ]
  },
  {
    id: 'text',
    name: '文本工具',
    icon: '📄',
    tools: [
      {
        id: 'text-comparer',
        name: '文本比较',
        description: '比较两个文本的差异',
        icon: '🔍',
        categoryId: 'text'
      },
      {
        id: 'escape-unescape',
        name: '转义/反转义',
        description: '文本转义与反转义',
        icon: '🔄',
        categoryId: 'text'
      },
      {
        id: 'markdown-preview',
        name: 'Markdown 预览',
        description: '实时预览 Markdown',
        icon: '📝',
        categoryId: 'text'
      }
    ]
  }
]

// 特殊工具ID，用于标识"全部工具"视图
const ALL_TOOLS_VIEW_ID = 'all-tools-view'

// 最近使用工具存储
const RECENT_TOOLS_KEY = 'recent-tools'
const MAX_RECENT_TOOLS = 10

// 搜索相关
const searchQuery = ref('')
const selectedToolId = ref(ALL_TOOLS_VIEW_ID)
const expandedCategories = ref<Set<string>>(new Set())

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
  const results: Tool[] = []
  const seenToolIds = new Set<string>()

  toolCategories.forEach(category => {
    category.tools.forEach(tool => {
      // 跳过重复工具，只添加一次
      if (!seenToolIds.has(tool.id) &&
          (tool.name.toLowerCase().includes(query) ||
           tool.description.toLowerCase().includes(query))) {
        results.push(tool)
        seenToolIds.add(tool.id)
      }
    })
  })

  return results
})

// 计算属性：是否显示搜索结果
const showSearchResults = computed(() => {
  return searchQuery.value.trim() !== '' && filteredTools.value.length > 0
})

// 计算属性：当前选中的工具
const selectedTool = computed(() => {
  // 如果是全部工具视图，返回一个虚拟工具对象
  if (selectedToolId.value === ALL_TOOLS_VIEW_ID) {
    return {
      id: ALL_TOOLS_VIEW_ID,
      name: '所有工具',
      description: '浏览并使用我们提供的所有开发工具',
      icon: '📦',
      categoryId: 'all-tools'
    }
  }

  for (const category of toolCategories) {
    const tool = category.tools.find(t => t.id === selectedToolId.value)
    if (tool) {
      return tool
    }
  }
  return toolCategories[0].tools[0]
})

// 计算属性：当前选中工具的分类
const selectedCategory = computed(() => {
  return toolCategories.find(cat => cat.id === selectedTool.value.categoryId)
})

// 初始化：填充"全部工具"分类
const allToolsCategory = toolCategories.find(cat => cat.id === 'all-tools')
if (allToolsCategory) {
  // 收集所有分类的工具
  const allTools: Tool[] = []
  for (const category of toolCategories) {
    if (category.id !== 'all-tools') {
      allTools.push(...category.tools)
    }
  }
  allToolsCategory.tools = allTools
}

// 加载最近使用工具
loadRecentTools()

// 计算属性：按最近使用排序的所有工具
const sortedTools = computed(() => {
  const allTools = toolCategories[0].tools

  // 复制工具数组，避免修改原数组
  const toolsCopy = [...allTools]

  // 按最近使用顺序排序
  return toolsCopy.sort((a, b) => {
    const indexA = recentToolIds.value.indexOf(a.id)
    const indexB = recentToolIds.value.indexOf(b.id)

    // 最近使用的工具排在前面
    if (indexA !== -1 && indexB !== -1) {
      return indexA - indexB
    }

    // 只有一个在最近使用列表中，优先显示
    if (indexA !== -1) return -1
    if (indexB !== -1) return 1

    // 都不在最近使用列表中，按名称排序
    return a.name.localeCompare(b.name)
  })
})

// 切换工具
const selectTool = (toolId: string) => {
  selectedToolId.value = toolId
  searchQuery.value = ''

  // 只有当切换到具体工具时，才记录使用历史
  if (toolId !== ALL_TOOLS_VIEW_ID) {
    updateRecentTools(toolId)
  }
}

// 切换分类展开/折叠
const toggleCategory = (categoryId: string) => {
  if (expandedCategories.value.has(categoryId)) {
    expandedCategories.value.delete(categoryId)
  } else {
    expandedCategories.value.add(categoryId)
  }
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

// 工具状态：JSON格式化
const jsonInput = ref('')
const jsonOutput = ref('')
const jsonError = ref('')

// 格式化JSON
const formatJson = () => {
  try {
    const parsed = JSON.parse(jsonInput.value)
    jsonOutput.value = JSON.stringify(parsed, null, 2)
    jsonError.value = ''
  } catch (error) {
    jsonError.value = `格式化失败: ${error instanceof Error ? error.message : String(error)}`
  }
}

// 压缩JSON
const minifyJson = () => {
  try {
    const parsed = JSON.parse(jsonInput.value)
    jsonOutput.value = JSON.stringify(parsed)
    jsonError.value = ''
  } catch (error) {
    jsonError.value = `压缩失败: ${error instanceof Error ? error.message : String(error)}`
  }
}

// 验证JSON
const validateJson = () => {
  try {
    JSON.parse(jsonInput.value)
    jsonError.value = 'JSON格式有效！'
  } catch (error) {
    jsonError.value = `验证失败: ${error instanceof Error ? error.message : String(error)}`
  }
}

// Base64编解码状态
const base64Input = ref('')
const base64Output = ref('')
const base64Error = ref('')

// Base64编码
const encodeBase64 = () => {
  try {
    const encoder = new TextEncoder()
    const data = encoder.encode(base64Input.value)
    base64Output.value = btoa(String.fromCharCode(...data))
    base64Error.value = ''
  } catch (error) {
    base64Error.value = `编码失败: ${error instanceof Error ? error.message : String(error)}`
  }
}

// Base64解码
const decodeBase64 = () => {
  try {
    const decoded = atob(base64Input.value)
    base64Output.value = decoded
    base64Error.value = ''
  } catch (error) {
    base64Error.value = `解码失败: ${error instanceof Error ? error.message : String(error)}`
  }
}

// 时间戳转换状态
const timestampInput = ref('')
const timestampResults = ref({
  seconds: '',
  milliseconds: '',
  local: '',
  utc: '',
  iso: ''
})
const timestampError = ref('')

// 转换时间戳
const convertTimestamp = () => {
  try {
    let date
    const input = timestampInput.value.trim()

    const num = Number(input)
    if (!isNaN(num)) {
      if (input.length === 10 || (input.includes('.') && input.split('.')[0].length === 10)) {
        date = new Date(num * 1000)
      } else {
        date = new Date(num)
      }
    } else {
      date = new Date(input)
    }

    if (isNaN(date.getTime())) {
      throw new Error('无效的时间戳或日期格式')
    }

    timestampResults.value = {
      seconds: Math.floor(date.getTime() / 1000).toString(),
      milliseconds: date.getTime().toString(),
      local: date.toLocaleString(),
      utc: date.toUTCString(),
      iso: date.toISOString()
    }

    timestampError.value = ''
  } catch (error) {
    timestampError.value = `转换失败: ${error instanceof Error ? error.message : String(error)}`
    timestampResults.value = {
      seconds: '',
      milliseconds: '',
      local: '',
      utc: '',
      iso: ''
    }
  }
}

// 获取当前时间戳
const getCurrentTimestamp = () => {
  const now = new Date()
  timestampInput.value = now.getTime().toString()
  convertTimestamp()
}
</script>

<template>
  <div class="devtoys-container">
    <!-- 左侧工具面板 -->
    <aside class="sidebar">
      <!-- 搜索框 -->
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

      <!-- 工具分类列表 -->
      <nav class="tool-nav">
        <div
          v-for="category in toolCategories"
          :key="category.id"
          class="category-section"
        >
          <div
            class="category-header"
            @click="category.id === 'all-tools' ? selectTool(ALL_TOOLS_VIEW_ID) : toggleCategory(category.id)"
            :class="{ active: category.id === 'all-tools' && selectedToolId === ALL_TOOLS_VIEW_ID }"
          >
            <span class="category-icon">{{ category.icon }}</span>
            <span class="category-name">{{ category.name }}</span>
            <span
              v-if="category.id !== 'all-tools'"
              class="expand-icon"
              :class="{ expanded: expandedCategories.has(category.id) }"
            >
              ▶
            </span>
          </div>

          <!-- 工具列表：除了"全部工具"分类外显示 -->
          <div
            v-if="expandedCategories.has(category.id) && category.id !== 'all-tools'"
            class="tool-list"
          >
            <div
              v-for="tool in category.tools"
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
          </div>
        </div>
      </nav>
    </aside>

    <!-- 主内容区域 -->
    <main class="main-content">
      <!-- 全部工具卡片视图 -->
      <div v-if="selectedToolId === ALL_TOOLS_VIEW_ID">
        <header class="tool-header">
          <div class="tool-header-info">
            <h1 class="tool-title">
              <span class="tool-title-icon">📦</span>
              所有工具
            </h1>
            <p class="tool-description">浏览并使用我们提供的所有开发工具</p>
          </div>
        </header>

        <div class="tool-content">
          <div class="tools-grid">
            <div
              v-for="tool in sortedTools"
              :key="tool.id"
              @click="selectTool(tool.id)"
              class="tool-card"
            >
              <div class="tool-card-header">
                <span class="tool-card-icon">{{ tool.icon }}</span>
              </div>
              <div class="tool-card-body">
                <h3 class="tool-card-name">{{ tool.name }}</h3>
                <p class="tool-card-description">{{ tool.description }}</p>
              </div>
              <div class="tool-card-footer">
                <span class="tool-card-category">
                  {{ toolCategories.find(c => c.id === tool.categoryId)?.icon }}
                  {{ toolCategories.find(c => c.id === tool.categoryId)?.name }}
                </span>
              </div>
            </div>
          </div>
        </div>
      </div>

      <!-- 单个工具视图 -->
      <div v-else>
        <!-- 工具头部 -->
        <header class="tool-header">
          <div class="tool-header-info">
            <h1 class="tool-title">
              <span class="tool-title-icon">{{ selectedTool.icon }}</span>
              {{ selectedTool.name }}
            </h1>
            <p class="tool-description">{{ selectedTool.description }}</p>
          </div>
          <div class="tool-category-badge">
            {{ selectedCategory?.icon }} {{ selectedCategory?.name }}
          </div>
        </header>

        <!-- 工具内容 -->
        <div class="tool-content">
        <!-- JSON格式化工具 -->
        <div v-if="selectedToolId === 'json-formatter'" class="tool-panel">
          <div class="tool-actions">
            <button class="action-btn" @click="formatJson" :disabled="!jsonInput">格式化</button>
            <button class="action-btn" @click="minifyJson" :disabled="!jsonInput">压缩</button>
            <button class="action-btn" @click="validateJson" :disabled="!jsonInput">验证</button>
            <button class="action-btn" @click="jsonInput = ''; jsonOutput = ''; jsonError = ''">清空</button>
          </div>

          <div class="editor-container">
            <div class="editor-panel">
              <div class="editor-header">
                <span>输入</span>
              </div>
              <textarea
                v-model="jsonInput"
                placeholder="请输入JSON字符串..."
                class="code-editor"
                rows="15"
              ></textarea>
            </div>

            <div class="editor-panel">
              <div class="editor-header">
                <span>输出</span>
                <button
                  class="copy-btn"
                  @click="copyToClipboard(jsonOutput)"
                  :disabled="!jsonOutput"
                >
                  📋 复制
                </button>
              </div>
              <textarea
                v-model="jsonOutput"
                readonly
                class="code-editor"
                rows="15"
              ></textarea>
            </div>
          </div>

          <div v-if="jsonError" class="error-message">
            ❌ {{ jsonError }}
          </div>
        </div>

        <!-- Base64编解码工具 -->
        <div v-else-if="selectedToolId === 'base64'" class="tool-panel">
          <div class="tool-actions">
            <button class="action-btn" @click="encodeBase64" :disabled="!base64Input">编码</button>
            <button class="action-btn" @click="decodeBase64" :disabled="!base64Input">解码</button>
            <button class="action-btn" @click="base64Input = ''; base64Output = ''; base64Error = ''">清空</button>
          </div>

          <div class="editor-container">
            <div class="editor-panel">
              <div class="editor-header">
                <span>输入</span>
              </div>
              <textarea
                v-model="base64Input"
                placeholder="请输入要编码/解码的文本..."
                class="code-editor"
                rows="15"
              ></textarea>
            </div>

            <div class="editor-panel">
              <div class="editor-header">
                <span>输出</span>
                <button
                  class="copy-btn"
                  @click="copyToClipboard(base64Output)"
                  :disabled="!base64Output"
                >
                  📋 复制
                </button>
              </div>
              <textarea
                v-model="base64Output"
                readonly
                class="code-editor"
                rows="15"
              ></textarea>
            </div>
          </div>

          <div v-if="base64Error" class="error-message">
            ❌ {{ base64Error }}
          </div>
        </div>

        <!-- 时间戳转换工具 -->
        <div v-else-if="selectedToolId === 'timestamp'" class="tool-panel">
          <div class="tool-actions">
            <button class="action-btn" @click="convertTimestamp" :disabled="!timestampInput">转换</button>
            <button class="action-btn" @click="getCurrentTimestamp">当前时间戳</button>
            <button class="action-btn" @click="timestampInput = ''; timestampResults = { seconds: '', milliseconds: '', local: '', utc: '', iso: '' }; timestampError = ''">清空</button>
          </div>

          <div class="timestamp-input-section">
            <textarea
              v-model="timestampInput"
              placeholder="请输入时间戳（秒/毫秒）或日期字符串..."
              class="code-editor"
              rows="5"
            ></textarea>
          </div>

          <div v-if="timestampError" class="error-message">
            ❌ {{ timestampError }}
          </div>

          <div v-if="Object.values(timestampResults).some(v => v)" class="timestamp-results">
            <div class="result-grid">
              <div class="result-item">
                <strong>Unix时间戳（秒）:</strong>
                <div class="result-value">
                  {{ timestampResults.seconds }}
                  <button
                    class="copy-btn-small"
                    @click="copyToClipboard(timestampResults.seconds)"
                  >
                    📋
                  </button>
                </div>
              </div>

              <div class="result-item">
                <strong>Unix时间戳（毫秒）:</strong>
                <div class="result-value">
                  {{ timestampResults.milliseconds }}
                  <button
                    class="copy-btn-small"
                    @click="copyToClipboard(timestampResults.milliseconds)"
                  >
                    📋
                  </button>
                </div>
              </div>

              <div class="result-item">
                <strong>本地时间:</strong>
                <div class="result-value">
                  {{ timestampResults.local }}
                  <button
                    class="copy-btn-small"
                    @click="copyToClipboard(timestampResults.local)"
                  >
                    📋
                  </button>
                </div>
              </div>

              <div class="result-item">
                <strong>UTC时间:</strong>
                <div class="result-value">
                  {{ timestampResults.utc }}
                  <button
                    class="copy-btn-small"
                    @click="copyToClipboard(timestampResults.utc)"
                  >
                    📋
                  </button>
                </div>
              </div>

              <div class="result-item">
                <strong>ISO格式:</strong>
                <div class="result-value">
                  {{ timestampResults.iso }}
                  <button
                    class="copy-btn-small"
                    @click="copyToClipboard(timestampResults.iso)"
                  >
                    📋
                  </button>
                </div>
              </div>
            </div>
          </div>
        </div>

        <!-- 其他工具占位符 -->
        <div v-else class="tool-panel">
          <div class="placeholder-content">
            <div class="placeholder-icon">🔧</div>
            <h2>工具开发中</h2>
            <p>该工具正在开发中，敬请期待！</p>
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
  border-bottom: 1px solid #e2e8f0;
  position: relative;
  background: #fafbfc;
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

/* 工具导航 */
.tool-nav {
  flex: 1;
  overflow-y: auto;
  padding: 8px 0;
}

/* 分类区域 */
.category-section {
  margin-bottom: 8px;
}

.category-header {
  display: flex;
  align-items: center;
  padding: 10px 16px;
  cursor: pointer;
  font-weight: 600;
  transition: background-color 0.2s ease;
  user-select: none;
}

.category-header:hover {
  background-color: #f8f9fa;
}

.category-icon {
  margin-right: 8px;
  font-size: 16px;
}

.category-name {
  flex: 1;
}

.expand-icon {
  font-size: 12px;
  transition: transform 0.2s ease;
}

.expand-icon.expanded {
  transform: rotate(90deg);
}

/* 工具列表 */
.tool-list {
  padding: 4px 0;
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
}

/* 工具头部 */
.tool-header {
  background: #ffffff;
  padding: 20px 24px;
  border-bottom: 1px solid #e2e8f0;
  display: flex;
  justify-content: space-between;
  align-items: center;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.05);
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

.tool-category-badge {
  background: #f0f0f0;
  color: #666;
  padding: 6px 12px;
  border-radius: 16px;
  font-size: 12px;
  font-weight: 500;
  display: flex;
  align-items: center;
  gap: 6px;
}

/* 工具内容区域 */
.tool-content {
  flex: 1;
  padding: 24px;
  overflow-y: auto;
  background: #f8fafc;
}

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

/* 编辑器容器 */
.editor-container {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 20px;
  margin: 20px 0;
}

.editor-panel {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.editor-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  font-weight: 600;
  color: #333;
  font-size: 14px;
}

.copy-btn {
  background: #f0f0f0;
  color: #666;
  border: none;
  padding: 6px 12px;
  border-radius: 4px;
  font-size: 12px;
  cursor: pointer;
  transition: all 0.2s ease;
}

.copy-btn:hover:not(:disabled) {
  background: #e0e0e0;
  color: #333;
}

.copy-btn:disabled {
  opacity: 0.6;
  cursor: not-allowed;
}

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

/* 时间戳工具样式 */
.timestamp-input-section {
  margin: 20px 0;
}

.timestamp-results {
  margin-top: 20px;
  background: #f8f9fa;
  padding: 16px;
  border-radius: 6px;
  border: 1px solid #e0e0e0;
}

.result-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(300px, 1fr));
  gap: 16px;
}

.result-item {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.result-item strong {
  font-size: 13px;
  color: #666;
  font-weight: 600;
}

.result-value {
  display: flex;
  align-items: center;
  gap: 8px;
  background: white;
  padding: 8px 12px;
  border-radius: 4px;
  border: 1px solid #e0e0e0;
  font-family: 'Monaco', 'Menlo', 'Ubuntu Mono', monospace;
  font-size: 13px;
  color: #333;
  word-break: break-all;
}

.copy-btn-small {
  background: none;
  border: none;
  color: #666;
  cursor: pointer;
  padding: 4px;
  border-radius: 3px;
  font-size: 12px;
  transition: all 0.2s ease;
}

.copy-btn-small:hover {
  background: #f0f0f0;
  color: #333;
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

/* 全部工具卡片视图样式 */
.all-tools-view {
  display: flex;
  flex-direction: column;
  height: 100%;
}

.all-tools-header {
  background: #ffffff;
  padding: 20px 24px;
  border-bottom: 1px solid #e2e8f0;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.05);
}

.all-tools-title {
  font-size: 24px;
  font-weight: 700;
  color: #333;
  margin: 0 0 8px 0;
  display: flex;
  align-items: center;
  gap: 8px;
}

.all-tools-icon {
  font-size: 20px;
}

.all-tools-description {
  font-size: 14px;
  color: #666;
  margin: 0;
}

.all-tools-content {
  flex: 1;
  padding: 24px;
  overflow-y: auto;
  background: #f8fafc;
  max-height: calc(100vh - 120px);
}

.tool-content {
  overflow-y: auto;
  max-height: calc(100vh - 120px);
}

.tools-grid {
  display: flex;
  flex-wrap: wrap;
  gap: 20px;
  justify-content: flex-start;
}

.tool-card {
  flex: 1;
  min-width: 300px;
  max-width: calc(33.333% - 20px);
  background: #ffffff;
  border: 1px solid #e2e8f0;
  border-radius: 10px;
  padding: 20px;
  cursor: pointer;
  transition: all 0.2s ease;
  box-shadow: 0 2px 4px rgba(0, 0, 0, 0.05);
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.tool-card:hover {
  transform: translateY(-2px);
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.1);
  border-color: #667eea;
}

.tool-card-header {
  display: flex;
  align-items: center;
}

.tool-card-icon {
  font-size: 24px;
  background: #f0f4ff;
  padding: 12px;
  border-radius: 8px;
  color: #667eea;
}

.tool-card-body {
  flex: 1;
}

.tool-card-name {
  font-size: 18px;
  font-weight: 600;
  color: #333;
  margin: 0 0 8px 0;
}

.tool-card-description {
  font-size: 14px;
  color: #666;
  margin: 0;
  line-height: 1.5;
}

.tool-card-footer {
  display: flex;
  align-items: center;
}

.tool-card-category {
  font-size: 12px;
  color: #888;
  background: #f8f9fa;
  padding: 4px 8px;
  border-radius: 4px;
  display: flex;
  align-items: center;
  gap: 4px;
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