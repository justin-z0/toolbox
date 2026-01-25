<script setup lang="ts">
import { ref, reactive, onMounted, computed, watch } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { ask, message } from '@tauri-apps/plugin-dialog';

// 定义组件的props和emit
const props = defineProps<{
  isActive: boolean;
}>();

// 密码生成工具状态
const generatedPassword = ref('');
const passwordLength = ref(12);
const includeUppercase = ref(true);
const includeLowercase = ref(true);
const includeNumbers = ref(true);
const includeSpecialChars = ref(true);

// 生成密码
const generatePassword = () => {
  const uppercaseChars = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ';
  const lowercaseChars = 'abcdefghijklmnopqrstuvwxyz';
  const numberChars = '0123456789';
  const specialChars = '!@#$%^&*()_+-=[]{}|;:,.<>?';

  let charSet = '';
  if (includeUppercase.value) charSet += uppercaseChars;
  if (includeLowercase.value) charSet += lowercaseChars;
  if (includeNumbers.value) charSet += numberChars;
  if (includeSpecialChars.value) charSet += specialChars;

  // 确保至少有一种字符类型被选中
  if (charSet === '') {
    charSet = lowercaseChars; // 默认使用小写字母
  }

  let password = '';
  for (let i = 0; i < passwordLength.value; i++) {
    const randomIndex = Math.floor(Math.random() * charSet.length);
    password += charSet[randomIndex];
  }

  generatedPassword.value = password;
};


// 复制密码到剪贴板
const handleCopyPassword = (text: string) => {
  try {
    navigator.clipboard.writeText(text)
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
};

// 密码管理功能
// 定义密码项接口
interface PasswordItem {
  app_name: string;
  account: string;
  password: string;
}

// 密码列表
const passwordList = reactive<PasswordItem[]>([]);
const loading = ref(false);
// 搜索关键词
const searchKeyword = ref('');
// 密码列表展开/折叠状态
const isPasswordListExpanded = ref(false);

// 过滤后的密码列表
const filteredPasswords = computed(() => {
  if (!searchKeyword.value) {
    return passwordList;
  }
  const keyword = searchKeyword.value.toLowerCase();
  return passwordList.filter(item =>
    item.app_name.toLowerCase().includes(keyword)
  );
});

// 加载密码列表
const loadPasswords = async () => {
  loading.value = true;
  try {
    const result = await invoke<PasswordItem[]>('get_all_accounts');
    passwordList.splice(0, passwordList.length, ...result);
  } catch (error) {
      console.error('加载密码失败:', error);
      await message('加载密码失败: ' + (error as Error).message, {
        title: '加载失败',
        kind: 'error'
      });
    } finally {
    loading.value = false;
  }
};

// 组件初始化时加载密码
onMounted(() => {
  if (props.isActive) {
    loadPasswords();
  }
});

// 监听isActive变化，当组件激活时加载密码
watch(() => props.isActive, (newValue) => {
  if (newValue) {
    loadPasswords();
  }
});

// 新建/编辑密码表单
const isEditMode = ref(false);
const currentPassword = reactive<Partial<PasswordItem>>({});
// 用于编辑时存储原始主键
const originalPrimaryKey = reactive({ app_name: '', account: '' });

// 打开添加密码表单
const openAddPasswordForm = () => {
  isEditMode.value = false;
  currentPassword.app_name = '';
  currentPassword.account = '';
  currentPassword.password = '';
  document.getElementById('password-form-modal')?.classList.add('open');
};

// 打开编辑密码表单
const openEditPasswordForm = (item: PasswordItem) => {
  isEditMode.value = true;
  currentPassword.app_name = item.app_name;
  currentPassword.account = item.account;
  currentPassword.password = item.password;
  // 保存原始主键
  originalPrimaryKey.app_name = item.app_name;
  originalPrimaryKey.account = item.account;
  document.getElementById('password-form-modal')?.classList.add('open');
};

// 关闭表单
const closeForm = () => {
  document.getElementById('password-form-modal')?.classList.remove('open');
};

// 保存密码
const savePassword = async () => {
  if (!currentPassword.app_name || !currentPassword.account || !currentPassword.password) {
    await message('请填写完整的密码信息', {
      title: '提示',
      kind: 'info'
    });
    return;
  }

  try {
    if (isEditMode.value) {
      // 编辑现有密码
      await invoke('update_account', {
        oldAppName: originalPrimaryKey.app_name,
        oldAccount: originalPrimaryKey.account,
        newAppName: currentPassword.app_name,
        newAccount: currentPassword.account,
        password: currentPassword.password
      });
    } else {
      // 添加新密码
      await invoke('add_account', {
        appName: currentPassword.app_name,
        account: currentPassword.account,
        password: currentPassword.password
      });
    }
    // 重新加载密码列表
    await loadPasswords();
    closeForm();
  } catch (error) {
    console.error('保存密码失败:', error);
    await message('保存密码失败: ' + (error as Error).message, {
      title: '保存失败',
      kind: 'error'
    });
  }
};

// 删除密码
const deletePassword = async (app_name: string, account: string) => {
  if (await ask('确定要删除这个密码吗？', {
    title: '确认删除',
    kind: 'warning'
  })) {
    try {
      await invoke('delete_account', {
        appName: app_name,
        account: account
      });
      // 重新加载密码列表
      await loadPasswords();
    } catch (error) {
      console.error('删除密码失败:', error);
      await message('删除密码失败: ' + (error as Error).message, {
        title: '删除失败',
        kind: 'error'
      });
    }
  }
};


</script>

<template>
  <div v-if="isActive" class="tool-panel">
    <!-- 密码生成功能 -->
    <div class="password-generator-section">
      <h2>密码生成</h2>
      <div class="tool-actions">
        <button class="action-btn" @click="generatePassword">生成密码</button>
        <button class="action-btn" @click="handleCopyPassword(generatedPassword)" :disabled="!generatedPassword">复制密码</button>
      </div>

      <div class="password-settings">
        <h3>密码设置</h3>
        <div class="settings-grid">
          <div class="setting-item">
            <label>密码长度</label>
            <input type="number" v-model.number="passwordLength" min="4" max="128" />
          </div>
          <div class="setting-item">
            <label>包含大写字母</label>
            <input type="checkbox" v-model="includeUppercase" />
          </div>
          <div class="setting-item">
            <label>包含小写字母</label>
            <input type="checkbox" v-model="includeLowercase" />
          </div>
          <div class="setting-item">
            <label>包含数字</label>
            <input type="checkbox" v-model="includeNumbers" />
          </div>
          <div class="setting-item">
            <label>包含特殊字符</label>
            <input type="checkbox" v-model="includeSpecialChars" />
          </div>
        </div>
      </div>

      <div class="password-result">
        <h3>生成的密码</h3>
        <div class="result-display">
          <div
            class="code-editor"
          >{{ generatedPassword}}</div>
        </div>
      </div>
    </div>

    <!-- 密码管理功能 -->
    <div class="password-manager-section">
      <h2>密码管理</h2>
      <div class="password-manager-header">
        <div class="search-bar">
          <input
            type="text"
            v-model="searchKeyword"
            placeholder="搜索应用、账户或密码..."
            class="search-input"
            :disabled="!isPasswordListExpanded"
          />
        </div>
        <div class="action-buttons">
          <button class="action-btn" @click="openAddPasswordForm" :disabled="!isPasswordListExpanded">添加密码</button>
          <button class="action-btn" @click="isPasswordListExpanded = !isPasswordListExpanded">
            {{ isPasswordListExpanded ? '折叠列表' : '展开列表' }}
          </button>
        </div>
      </div>

      <div class="password-list" v-if="isPasswordListExpanded">
        <table class="password-table">
          <thead>
            <tr>
              <th>应用</th>
              <th>账户</th>
              <th>密码</th>
              <th>操作</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="item in filteredPasswords" :key="`${item.app_name}-${item.account}`">
              <td>{{ item.app_name }}</td>
              <td>{{ item.account }}</td>
              <td class="password-cell">
                <span>********</span>
                <button class="copy-btn" @click="handleCopyPassword(item.password)">复制</button>
              </td>
              <td>
                <div class="actions-cell">
                <button class="edit-btn" @click="openEditPasswordForm(item)">编辑</button>
                <button class="delete-btn" @click="deletePassword(item.app_name, item.account)">删除</button>
                </div>
              </td>
            </tr>
            <tr v-if="filteredPasswords.length === 0">
              <td colspan="4" class="empty-state">
                {{ passwordList.length > 0 ? '没有匹配的密码' : '暂无密码，点击"添加密码"开始' }}
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </div>

    <!-- 密码表单模态框 -->
    <div id="password-form-modal" class="modal">
      <div class="modal-content">
        <div class="modal-header">
          <h3>{{ isEditMode ? '编辑密码' : '添加密码' }}</h3>
          <button class="close-btn" @click="closeForm">&times;</button>
        </div>
        <div class="modal-body">
          <form @submit.prevent="savePassword">
            <div class="form-group">
              <label>应用:</label>
              <input type="text" v-model="currentPassword.app_name" placeholder="例如：GitHub" required />
            </div>
            <div class="form-group">
              <label>账户:</label>
              <input type="text" v-model="currentPassword.account" placeholder="例如：username" required />
            </div>
            <div class="form-group">
              <label>密码:</label>
              <input type="text" v-model="currentPassword.password" placeholder="输入密码或从上方复制" required />
            </div>
            <div class="form-actions">
              <button type="button" class="cancel-btn" @click="closeForm">取消</button>
              <button type="submit" class="save-btn">保存</button>
            </div>
          </form>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
/* 通用样式 */
.tool-panel {
  padding: 20px;
}

.action-btn {
  padding: 10px 20px;
  background: #409eff;
  color: white;
  border: none;
  border-radius: 4px;
  cursor: pointer;
  font-size: 14px;
  margin-right: 10px;
  transition: background-color 0.3s;
}

.action-btn:hover {
  background: #66b1ff;
}

.action-btn:disabled {
  background: #c6e2ff;
  cursor: not-allowed;
}

/* 密码生成功能样式 */
.password-generator-section {
  margin-bottom: 40px;
  padding: 20px;
  background: #fafafa;
  border-radius: 8px;
  border: 1px solid #e0e0e0;
}

.password-generator-section h2,
.password-manager-section h2 {
  margin: 0 0 20px 0;
  font-size: 20px;
  font-weight: 600;
  color: #333;
}

.tool-actions {
  margin-bottom: 20px;
}

.password-settings {
  margin: 20px 0;
  padding: 16px;
  background: #f8f9fa;
  border-radius: 8px;
  border: 1px solid #e0e0e0;
}

.password-settings h3 {
  margin: 0 0 16px 0;
  font-size: 16px;
  font-weight: 600;
  color: #333;
}

.settings-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
  gap: 16px;
}

.setting-item {
  display: flex;
  align-items: center;
}

.setting-item label {
  font-size: 14px;
  color: #555;
  font-weight: 500;
}

.setting-item input[type="number"] {
  width: 80px;
  padding: 6px 8px;
  border: 1px solid #e2e8f0;
  border-radius: 4px;
  font-size: 14px;
}

.setting-item input[type="checkbox"] {
  width: 18px;
  height: 18px;
  cursor: pointer;
}

.password-result {
  margin: 20px 0;
  padding: 16px;
  background: #f8f9fa;
  border-radius: 8px;
  border: 1px solid #e0e0e0;
  box-sizing: border-box;
}

.password-result h3 {
  margin: 0 0 12px 0;
  font-size: 16px;
  font-weight: 600;
  color: #333;
}

.result-display {
  margin-top: 8px;
}

.code-editor {
  width: 100%;
  padding: 12px;
  border: 1px solid #e2e8f0;
  border-radius: 4px;
  font-family: monospace;
  font-size: 14px;
  background: white;
  min-height: 80px;
  white-space: pre-wrap;
  word-break: break-all;
  display: flex;
  align-items: center;
  box-sizing: border-box;
}

/* 密码管理功能样式 */
.password-manager-section {
  margin-top: 40px;
  padding: 20px;
  background: #fafafa;
  border-radius: 8px;
  border: 1px solid #e0e0e0;
}

.password-manager-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 20px;
  flex-wrap: wrap;
  gap: 16px;
}

.search-bar {
  width: 300px;
  max-width: 100%;
}

.search-input {
  width: 100%;
  padding: 10px 16px;
  border: 1px solid #e2e8f0;
  border-radius: 4px;
  font-size: 14px;
  transition: border-color 0.3s, box-shadow 0.3s;
}

.search-input:focus {
  outline: none;
  border-color: #409eff;
  box-shadow: 0 0 0 2px rgba(64, 158, 255, 0.1);
}

.action-buttons {
  display: flex;
  gap: 10px;
}

.password-list {
  background: white;
  border-radius: 8px;
  box-shadow: 0 2px 4px rgba(0, 0, 0, 0.1);
  overflow: hidden;
}

/* 简化表格样式，确保操作列显示正确 */
.password-table {
  width: 100%;
  border-collapse: collapse;
  background: white;
}

.password-table th {
  background: #f8f9fa;
  font-weight: 600;
  color: #333;
  font-size: 14px;
  padding: 12px 16px;
  text-align: left;
  border-bottom: 1px solid #f0f0f0;
  white-space: nowrap;
}

/* 为操作列设置固定宽度 */
.password-table th:nth-child(4) {
  width: 150px;
  min-width: 150px;
}

.password-table td {
  padding: 12px 16px;
  text-align: left;
  border-bottom: 1px solid #f0f0f0;
  white-space: nowrap;
  vertical-align: middle;
  width: 25%;
}

/* 为操作列设置固定宽度 */
.password-table td:nth-child(4) {
  width: 150px;
  min-width: 150px;
}

.password-table tr:hover {
  background: #fafafa;
}

.password-table tr:last-child td {
  border-bottom: none;
}

/* 密码单元格样式 */
.password-cell {
  display: flex;
  align-items: center;
  gap: 8px;
}

.copy-btn {
  padding: 4px 10px;
  background: #67c23a;
  color: white;
  border: none;
  border-radius: 3px;
  cursor: pointer;
  font-size: 12px;
  transition: background-color 0.3s;
}

.copy-btn:hover {
  background: #85ce61;
}

/* 操作单元格样式 */
.actions-cell {
  display: flex;
  gap: 8px;
}

.edit-btn,
.delete-btn {
  padding: 4px 10px;
  border: none;
  border-radius: 3px;
  cursor: pointer;
  font-size: 12px;
  transition: background-color 0.3s;
}

.edit-btn {
  background: #e6a23c;
  color: white;
}

.edit-btn:hover {
  background: #ebb563;
}

.delete-btn {
  background: #f56c6c;
  color: white;
}

.delete-btn:hover {
  background: #f78989;
}

.empty-state {
  text-align: center;
  color: #909399;
  padding: 40px 20px;
  font-style: italic;
}

/* 模态框样式 */
.modal {
  position: fixed;
  top: 0;
  left: 0;
  width: 100%;
  height: 100%;
  background: rgba(0, 0, 0, 0.5);
  display: flex;
  justify-content: center;
  align-items: center;
  z-index: 1000;
  opacity: 0;
  visibility: hidden;
  transition: opacity 0.3s, visibility 0.3s;
}

.modal.open {
  opacity: 1;
  visibility: visible;
}

.modal-content {
  background: white;
  border-radius: 8px;
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.15);
  width: 90%;
  max-width: 500px;
  max-height: 90vh;
  overflow-y: auto;
}

.modal-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 20px;
  border-bottom: 1px solid #f0f0f0;
}

.modal-header h3 {
  margin: 0;
  font-size: 18px;
  font-weight: 600;
  color: #333;
}

.close-btn {
  background: none;
  border: none;
  font-size: 24px;
  color: #909399;
  cursor: pointer;
  padding: 0;
  width: 30px;
  height: 30px;
  display: flex;
  align-items: center;
  justify-content: center;
  border-radius: 4px;
  transition: background-color 0.3s, color 0.3s;
}

.close-btn:hover {
  background: #f5f7fa;
  color: #606266;
}

.modal-body {
  padding: 20px;
}

.form-group {
  margin-bottom: 20px;
}

.form-group label {
  display: block;
  margin-bottom: 8px;
  font-size: 14px;
  font-weight: 500;
  color: #333;
}

.form-group input {
  width: 100%;
  padding: 10px;
  border: 1px solid #e2e8f0;
  border-radius: 4px;
  font-size: 14px;
  transition: border-color 0.3s;
}

.form-group input:focus {
  outline: none;
  border-color: #409eff;
}

.form-actions {
  display: flex;
  justify-content: flex-end;
  gap: 10px;
  margin-top: 30px;
}

.cancel-btn,
.save-btn {
  padding: 10px 20px;
  border: none;
  border-radius: 4px;
  cursor: pointer;
  font-size: 14px;
  transition: background-color 0.3s;
}

.cancel-btn {
  background: #f5f7fa;
  color: #606266;
}

.cancel-btn:hover {
  background: #e4e7ed;
}

.save-btn {
  background: #67c23a;
  color: white;
}

.save-btn:hover {
  background: #85ce61;
}
</style>
