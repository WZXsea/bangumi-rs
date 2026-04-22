<template>
  <v-layout class="fill-height fixed-layout">
    <!-- 左侧导航树 (AB 3.0 丝滑对齐版) -->
    <v-navigation-drawer
      v-model="drawer"
      :rail="rail"
      permanent
      class="navigation-drawer"
      elevation="0"
      :width="260"
      :rail-width="88"
    >
      <!-- 统一的侧边栏卡片容器 -->
      <div class="drawer-card-container">
        <div class="glass-bg"></div>
        
        <div class="nav-content">
          <!-- 顶部标题区 (对齐左锚点，避免弹跳) -->
          <div class="nav-header" @click.stop="rail = !rail">
            <div class="header-icon-box">
              <v-icon :icon="rail ? 'mdi-forwardburger' : 'mdi-backburger'" class="toggle-icon" />
            </div>
            <div class="app-title-wrapper" :class="{ 'opacity-0': rail }">
              <span class="app-title-text">菜单</span>
            </div>
          </div>

          <!-- 导航菜单 -->
          <div class="nav-menu">
            <div
              v-for="(item, i) in navItems"
              :key="i"
              class="nav-item"
              :class="{ active: currentRoute === item.to }"
              @click="$router.push(item.to)"
            >
              <div class="nav-icon-box">
                <v-icon :icon="item.icon" class="nav-icon" />
              </div>
              <div class="nav-text-wrapper" :class="{ 'opacity-0': rail }">
                <span class="nav-text">{{ item.title }}</span>
              </div>
            </div>
          </div>

          <v-spacer />

          <!-- 用户底脚 (对齐左锚点) -->
          <div class="nav-footer">
            <div class="footer-item" @click="uiStore.toggleTheme">
              <div class="footer-icon-box">
                <v-icon :icon="themeMode === 'dark' ? 'mdi-weather-sunny' : 'mdi-weather-night'" />
              </div>
              <div class="footer-text-wrapper" :class="{ 'opacity-0': rail }">
                <span class="footer-text">{{ themeMode === 'dark' ? 'Light' : 'Dark' }}</span>
              </div>
            </div>
            
            <div class="footer-item logout" @click="handleLogout">
              <div class="footer-icon-box">
                <v-icon icon="mdi-logout" />
              </div>
              <div class="footer-text-wrapper" :class="{ 'opacity-0': rail }">
                <span class="footer-text">退出登录</span>
              </div>
            </div>

            <div class="user-profile">
              <div class="user-avatar-box">
                <v-avatar size="28" color="primary">
                  <span class="text-caption text-white">{{ username.charAt(0).toUpperCase() }}</span>
                </v-avatar>
              </div>
              <div class="user-info-wrapper" :class="{ 'opacity-0': rail }">
                <span class="user-name">{{ username }}</span>
              </div>
            </div>
          </div>
        </div>
      </div>
    </v-navigation-drawer>

    <!-- 主要内容区域 (保持独立滚动) -->
    <v-main class="fill-height main-content">
      <router-view />
    </v-main>
  </v-layout>
</template>

<script setup lang="ts">
import { ref, computed } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useAuthStore } from '@/stores/auth'
import { useUIStore } from '@/stores/ui'

const route = useRoute()
const router = useRouter()
const currentRoute = computed(() => route.path)
const { username, logout } = useAuthStore()
const uiStore = useUIStore()
const themeMode = computed(() => uiStore.state.themeMode)

const navItems = [
  { title: '首页', icon: 'mdi-home', to: '/' },
  { title: '番剧列表', icon: 'mdi-view-grid', to: '/bangumi-list' },
  { title: '下载', icon: 'mdi-download', to: '/downloads' },
  { title: '仪表盘', icon: 'mdi-chart-box', to: '/dashboard' },
  { title: '设置', icon: 'mdi-cog', to: '/settings' }
]

const drawer = ref(true)
const rail = ref(true)

function handleLogout() {
  logout()
  router.push('/login')
}
</script>

<style scoped>
.navigation-drawer {
  background: transparent !important;
  border: none !important;
  transition: width 0.3s cubic-bezier(0.4, 0, 0.2, 1) !important;
}

/* 侧边栏卡片容器 */
.drawer-card-container {
  margin: 16px;
  height: calc(100vh - 32px);
  position: relative;
  border-radius: 20px;
  overflow: hidden;
  border: 1px solid rgba(var(--v-border-color), 0.12);
  box-shadow: 0 4px 24px rgba(0, 0, 0, 0.05);
  display: flex;
  flex-direction: column;
}

/* 增强背景毛玻璃 */
.glass-bg {
  position: absolute;
  inset: 0;
  background: rgba(var(--v-theme-surface), 0.98);
  backdrop-filter: blur(20px);
  -webkit-backdrop-filter: blur(20px);
}

/* 导航内容容器 */
.nav-content {
  position: relative;
  z-index: 1;
  height: 100%;
  display: flex;
  flex-direction: column;
}

/* 导航头部 (锁定高度防止跳动) */
.nav-header {
  height: 72px; /* 固定高度，确保图标 Y 轴不动 */
  padding: 0 16px;
  display: flex;
  align-items: center;
  cursor: pointer;
}

.header-icon-box {
  width: 24px;
  display: flex;
  justify-content: center;
  flex-shrink: 0;
}

.app-title-wrapper {
  margin-left: 16px;
  transition: all 0.3s cubic-bezier(0.4, 0, 0.2, 1);
  white-space: nowrap; /* 强制不换行 */
  overflow: hidden;
}

.app-title-text {
  font-size: 20px;
  font-weight: 800;
  color: rgb(var(--v-theme-on-surface));
}

/* 导航菜单 (对齐校准) */
.nav-menu {
  padding: 0;
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.nav-item {
  height: 48px;
  margin: 0 4px;
  border-radius: 12px;
  display: flex;
  align-items: center;
  padding: 0 12px;
  cursor: pointer;
  transition: all 0.3s cubic-bezier(0.4, 0, 0.2, 1);
  color: rgba(var(--v-theme-on-surface), 0.6);
  white-space: nowrap; /* 强制不换行 */
}

.nav-icon-box {
  width: 24px;
  display: flex;
  justify-content: center;
  flex-shrink: 0;
}

.nav-text-wrapper {
  margin-left: 16px;
  transition: all 0.3s cubic-bezier(0.4, 0, 0.2, 1);
  overflow: hidden;
  white-space: nowrap; /* 核心修复：防止展开时文字变竖排 */
}

/* 用户页脚 (同步锁定与防折行) */
.nav-footer {
  padding: 16px 4px;
  border-top: 1px solid rgba(var(--v-border-color), 0.05);
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.footer-item {
  height: 44px;
  display: flex;
  align-items: center;
  padding: 0 12px;
  cursor: pointer;
  border-radius: 10px;
  color: rgba(var(--v-theme-on-surface), 0.5);
  transition: all 0.2s;
  white-space: nowrap; /* 强制不换行 */
}

.footer-text-wrapper {
  margin-left: 16px;
  transition: all 0.3s ease;
  overflow: hidden;
  white-space: nowrap; /* 核心修复：防止退出登录变竖排 */
}

.user-profile {
  margin-top: 8px;
  padding: 8px 10px;
  display: flex;
  align-items: center;
  transition: all 0.3s ease;
  white-space: nowrap;
}

.user-info-wrapper {
  margin-left: 12px;
  transition: all 0.3s ease;
  overflow: hidden;
  white-space: nowrap; /* 防止用户名变竖排 */
}

.user-name {
  font-size: 14px;
  font-weight: 700;
  color: rgb(var(--v-theme-on-surface));
}

/* 通用动效类：彻底解决“弹跳感” */
.opacity-0 {
  opacity: 0 !important;
  pointer-events: none;
  width: 0 !important;
  margin-left: 0 !important;
  padding: 0 !important;
}

/* 轨道缩进模式：禁止居中，维持左锚点 */
:deep(.v-navigation-drawer--rail) {
  .nav-header, .nav-item, .footer-item, .user-profile {
    justify-content: flex-start !important;
  }
}

/* 内容独立滚动 */
.main-content {
  background: rgb(var(--v-theme-background)) !important;
  height: 100vh;
  overflow-y: auto !important;
}

.fixed-layout {
  height: 100vh;
  overflow: hidden;
}
</style>
