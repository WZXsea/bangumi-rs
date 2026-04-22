<template>
  <v-app>
    <router-view v-slot="{ Component }">
      <keep-alive>
        <component :is="Component" :key="$route.fullPath" />
      </keep-alive>
    </router-view>
    <SnackbarProvider />
  </v-app>
</template>

<script lang="ts" setup>
import { onMounted, watch } from 'vue'
import { useTheme } from 'vuetify'
import { useUIStore } from '@/stores/ui'
import SnackbarProvider from './components/SnackbarProvider.vue'

const uiStore = useUIStore()
const theme = useTheme()

// 核心：将 UI Store 的状态实时反映给 Vuetify
watch(
  () => uiStore.state.themeMode,
  (newMode) => {
    theme.global.name.value = newMode
  },
  { immediate: true }
)

watch(
  () => uiStore.state.primaryColor,
  (newColor) => {
    const currentTheme = theme.global.name.value
    // @ts-ignore: 动态修改 Vuetify 运行时主题颜色
    theme.themes.value[currentTheme].colors.primary = newColor
  },
  { immediate: true }
)

onMounted(async () => {
  await uiStore.fetchSettings()
})
</script>

<style>
/* 锁定视口，防止全局滚动 */
html,
body,
#app,
.v-application {
  font-family: 'Outfit', sans-serif !important;
  height: 100% !important;
  width: 100% !important;
  margin: 0 !important;
  padding: 0 !important;
  overflow: hidden !important;
  /* 增加页面底色，提升卡片层次感 */
  background-color: rgb(var(--v-theme-background)) !important;
  -webkit-font-smoothing: antialiased;
  -moz-osx-font-smoothing: grayscale;
}

/* 消除滚动条但保留功能 (针对某些浏览器) */
::-webkit-scrollbar {
  width: 6px;
  height: 6px;
}

::-webkit-scrollbar-thumb {
  background: rgba(var(--v-border-color), 0.2);
  border-radius: 10px;
}

::-webkit-scrollbar-track {
  background: transparent;
}
</style>
