import { reactive, watch, computed } from 'vue'
import { getUserSettings, updateUserSettings } from '@/api/api'

const THEME_MODE_KEY = 'bangumi_theme_mode'
const PRIMARY_COLOR_KEY = 'bangumi_primary_color'

interface UIState {
  themeMode: 'light' | 'dark'
  primaryColor: string
  loading: boolean
}

const state = reactive<UIState>({
  themeMode: (localStorage.getItem(THEME_MODE_KEY) as 'light' | 'dark') || 'dark',
  primaryColor: localStorage.getItem(PRIMARY_COLOR_KEY) || '#1867C0',
  loading: false
})

export const useUIStore = () => {
  // 从后端同步设置
  async function fetchSettings() {
    try {
      state.loading = true
      const settings = await getUserSettings()
      if (settings.theme_mode) {
        state.themeMode = settings.theme_mode as 'light' | 'dark'
        localStorage.setItem(THEME_MODE_KEY, state.themeMode)
      }
      if (settings.primary_color) {
        state.primaryColor = settings.primary_color
        localStorage.setItem(PRIMARY_COLOR_KEY, state.primaryColor)
      }
    } catch (error) {
      console.error('同步UI设置失败:', error)
    } finally {
      state.loading = false
    }
  }

  // 保存设置到后端
  async function saveSettings() {
    try {
      await updateUserSettings({
        theme_mode: state.themeMode,
        primary_color: state.primaryColor
      })
    } catch (error) {
      console.error('保存UI设置失败:', error)
    }
  }

  function setThemeMode(mode: 'light' | 'dark') {
    state.themeMode = mode
    localStorage.setItem(THEME_MODE_KEY, mode)
    saveSettings()
  }

  function toggleTheme() {
    const newMode = state.themeMode === 'light' ? 'dark' : 'light'
    setThemeMode(newMode)
  }

  function setPrimaryColor(color: string) {
    state.primaryColor = color
    localStorage.setItem(PRIMARY_COLOR_KEY, color)
    saveSettings()
  }

  return {
    state,
    themeMode: computed(() => state.themeMode),
    primaryColor: computed(() => state.primaryColor),
    loading: computed(() => state.loading),
    fetchSettings,
    setThemeMode,
    toggleTheme,
    setPrimaryColor
  }
}
