<script setup lang="ts">
import { ref } from 'vue';

// 定义组件的props和emit
const props = defineProps<{
  isActive: boolean;
}>();

const emit = defineEmits<{
  (e: 'copy', text: string): void;
}>();

// 时间戳转换工具状态
const timestampInput = ref('');
const timestampResults = ref({
  seconds: '',
  milliseconds: '',
  local: '',
  utc: '',
  iso: ''
});
const timestampError = ref('');

// 转换时间戳
const convertTimestamp = () => {
  try {
    let date;
    const input = timestampInput.value.trim();

    const num = Number(input);
    if (!isNaN(num)) {
      if (input.length === 10 || (input.includes('.') && input.split('.')[0].length === 10)) {
        date = new Date(num * 1000);
      } else {
        date = new Date(num);
      }
    } else {
      date = new Date(input);
    }

    if (isNaN(date.getTime())) {
      throw new Error('无效的时间戳或日期格式');
    }

    timestampResults.value = {
      seconds: Math.floor(date.getTime() / 1000).toString(),
      milliseconds: date.getTime().toString(),
      local: date.toLocaleString(),
      utc: date.toUTCString(),
      iso: date.toISOString()
    };

    timestampError.value = '';
  } catch (error) {
    timestampError.value = `转换失败: ${error instanceof Error ? error.message : String(error)}`;
    timestampResults.value = {
      seconds: '',
      milliseconds: '',
      local: '',
      utc: '',
      iso: ''
    };
  }
};

// 获取当前时间戳
const getCurrentTimestamp = () => {
  const now = new Date();
  timestampInput.value = now.getTime().toString();
  convertTimestamp();
};

// 清空所有内容
const clearAll = () => {
  timestampInput.value = '';
  timestampResults.value = {
    seconds: '',
    milliseconds: '',
    local: '',
    utc: '',
    iso: ''
  };
  timestampError.value = '';
};
</script>

<template>
  <div v-if="isActive" class="tool-panel">
    <div class="tool-actions">
      <button class="action-btn" @click="convertTimestamp" :disabled="!timestampInput">转换</button>
      <button class="action-btn" @click="getCurrentTimestamp">当前时间戳</button>
      <button class="action-btn" @click="clearAll">清空</button>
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
      <h3>转换结果</h3>
      <div class="result-grid">
        <div class="result-item">
          <strong>Unix时间戳（秒）:</strong>
          <div class="result-value">
            {{ timestampResults.seconds }}
            <button
              class="copy-btn-small"
              @click="emit('copy', timestampResults.seconds)"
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
              @click="emit('copy', timestampResults.milliseconds)"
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
              @click="emit('copy', timestampResults.local)"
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
              @click="emit('copy', timestampResults.utc)"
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
              @click="emit('copy', timestampResults.iso)"
            >
              📋
            </button>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
/* 时间戳工具样式 */
.timestamp-input-section {
  margin: 20px 0;
}

.timestamp-results {
  margin-top: 20px;
  background: #f8f9fa;
  padding: 16px;
  border-radius: 8px;
  border: 1px solid #e0e0e0;
}

.timestamp-results h3 {
  margin: 0 0 16px 0;
  font-size: 16px;
  font-weight: 600;
  color: #333;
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
</style>
