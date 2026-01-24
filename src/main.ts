import { createApp } from "vue";
import App from "./App.vue";

// 创建应用实例
const app = createApp(App);

// 在 release 版本下禁用开发者工具和右键菜单
if (import.meta.env.PROD) {
  // 禁用右键菜单
  window.addEventListener('contextmenu', (e) => {
    e.preventDefault();
  });

  // 禁用开发者工具快捷键
  window.addEventListener('keydown', (e) => {
    // F12
    if (e.key === 'F12') {
      e.preventDefault();
    }
    // Ctrl+Shift+I
    if (e.ctrlKey && e.shiftKey && e.key === 'I') {
      e.preventDefault();
    }
    // Ctrl+Shift+J
    if (e.ctrlKey && e.shiftKey && e.key === 'J') {
      e.preventDefault();
    }
    // Ctrl+Shift+C
    if (e.ctrlKey && e.shiftKey && e.key === 'C') {
      e.preventDefault();
    }
    // Cmd+Opt+I (Mac)
    if (e.metaKey && e.altKey && e.key === 'I') {
      e.preventDefault();
    }
  });
}

// 挂载应用
app.mount("#app");
