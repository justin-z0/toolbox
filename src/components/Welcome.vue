<script setup lang="ts">
import { ref, onMounted, onUnmounted } from 'vue';

// 当前时间
const currentTime = ref(new Date());

// 更新时间的函数
const updateTime = () => {
  currentTime.value = new Date();
};

// 组件挂载时启动定时器
onMounted(() => {
  // 立即更新一次时间
  updateTime();
  // 设置定时器，每秒更新一次
  const timer = setInterval(updateTime, 1000);

  // 组件卸载时清除定时器
  onUnmounted(() => {
    clearInterval(timer);
  });
});

// 格式化时间
const formatTime = (date: Date) => {
  return date.toLocaleTimeString('zh-CN', {
    hour12: false,
    hour: '2-digit',
    minute: '2-digit',
    second: '2-digit'
  });
};

// 格式化日期
const formatDate = (date: Date) => {
  return date.toLocaleDateString('zh-CN', {
    year: 'numeric',
    month: '2-digit',
    day: '2-digit',
    weekday: 'long'
  });
};
</script>

<template>
  <div class="tool-panel">
    <div class="welcome-content">
      <h2>欢迎使用工具盒</h2>

      <!-- 时钟显示 -->
      <div class="clock-container">
        <div class="clock-time">{{ formatTime(currentTime) }}</div>
        <div class="clock-date">{{ formatDate(currentTime) }}</div>
      </div>

      <p>从左侧菜单选择工具开始使用</p>
    </div>
  </div>
</template>

<style scoped>
.welcome-content {
  max-width: 600px;
  margin: 0 auto;
  text-align: center;
  padding: 60px 20px;
}

.welcome-content h2 {
  font-size: 28px;
  font-weight: 700;
  color: #333;
  margin: 0 0 40px 0;
}

.clock-container {
  background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
  border-radius: 20px;
  padding: 40px;
  margin-bottom: 40px;
  color: white;
  box-shadow: 0 10px 30px rgba(0, 0, 0, 0.15);
}

.clock-time {
  font-size: 48px;
  font-weight: 700;
  margin-bottom: 16px;
  font-family: 'Monaco', 'Menlo', 'Ubuntu Mono', monospace;
}

.clock-date {
  font-size: 18px;
  opacity: 0.9;
}

.welcome-content p {
  font-size: 16px;
  color: #666;
  margin: 0;
}
</style>