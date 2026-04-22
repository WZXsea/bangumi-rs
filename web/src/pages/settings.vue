<script setup lang="ts">
import { ref, onMounted, computed } from 'vue'
import { getConfig, updateConfig, getUserSettings, updateUserSettings } from '@/api/api'
import type { Config, ParserConfig, UserSettingsDto } from '@/api/model'
import { LogLevel } from '@/api/model'
import { useSnackbar } from '@/composables/useSnackbar'
import { useUIStore } from '@/stores/ui'

const { showSnackbar } = useSnackbar()
const uiStore = useUIStore()
const loading = ref(false)
const config = ref<Config>()
const userSettings = ref<UserSettingsDto>({})
const currentTab = ref(0)
const expandedPanels = ref<number[]>([])

// 密码显示切换状态
const showAlistPassword = ref(false)
const showQbPassword = ref(false)
const showTrPassword = ref(false)

// 计算属性：处理no_proxy数组与字符串的转换
const noProxyStr = computed({
  get() {
    if (!config.value?.proxy.no_proxy) return ''
    return config.value.proxy.no_proxy.join(',')
  },
  set(val: string) {
    if (!config.value) return
    config.value.proxy.no_proxy = val ? val.split(',').map(s => s.trim()) : []
  }
})

// 配置分组
const tabs = [
  { title: '基础配置', icon: 'mdi-tune' },
  { title: '界面个性化', icon: 'mdi-palette' },
  { title: '下载器配置', icon: 'mdi-download' },
  { title: '通知配置', icon: 'mdi-bell' },
  { title: '解析器配置', icon: 'mdi-file-search' },
  { title: '元数据配置', icon: 'mdi-database-search' }
]

// 日志级别选项
const logLevelOptions = [
  { title: '信息', value: LogLevel.Info },
  { title: '追踪', value: LogLevel.Trace },
  { title: '调试', value: LogLevel.Debug },
  { title: '警告', value: LogLevel.Warn },
  { title: '错误', value: LogLevel.Error }
]

// 解析器类型
type Parser = keyof ParserConfig
const parsers: Parser[] = ['raw', 'siliconflow', 'deepseek', 'deepbricks']

const isLLMParser = (parser: Parser) => parser !== 'raw'

// 加载配置
const loadConfig = async () => {
  try {
    loading.value = true
    config.value = await getConfig()
    userSettings.value = await getUserSettings()
  } catch (error) {
    console.error('加载配置失败:', error)
  } finally {
    loading.value = false
  }
}

// 保存配置
const saveConfig = async () => {
  if (!config.value) return

  try {
    loading.value = true
    await updateConfig(config.value)
    await updateUserSettings(userSettings.value)
    showSnackbar({
      text: '配置保存成功',
      color: 'success',
      location: 'top right'
    })
  } catch (error) {
    console.error('保存配置失败:', error)
    showSnackbar({
      text: `保存配置失败: ${error}`,
      color: 'error',
      location: 'top right'
    })
  } finally {
    loading.value = false
  }
}

// 重置配置
const resetConfig = async () => {
  if (confirm('确定要重置所有配置吗？这将恢复所有设置到默认值。')) {
    await loadConfig()
    showSnackbar({
      text: '配置已重置',
      color: 'info',
      location: 'top right'
    })
  }
}

onMounted(() => {
  loadConfig()
})
</script>

<template>
  <v-container fluid class="settings-page pa-4">
    <!-- 顶部标题栏 -->
    <v-row no-gutters class="mb-4">
      <v-col cols="12" class="d-flex justify-space-between align-center px-2">
        <div class="d-flex align-center">
          <v-icon icon="mdi-cog" size="28" class="mr-3" color="primary" />
          <h1 class="text-h5 font-weight-bold mb-0">系统配置</h1>
        </div>
        <div class="d-flex align-center gap-2">
          <v-btn
            prepend-icon="mdi-refresh"
            variant="tonal"
            size="small"
            class="text-none"
            :loading="loading"
            @click="resetConfig"
          >
            重置默认
          </v-btn>
          <v-btn
            color="primary"
            prepend-icon="mdi-content-save"
            size="small"
            class="text-none font-weight-bold"
            elevation="1"
            :loading="loading"
            @click="saveConfig"
          >
            保存更改
          </v-btn>
        </div>
      </v-col>
    </v-row>

    <!-- 导航切换 -->
    <v-card variant="flat" border class="mb-6 rounded-lg">
      <v-tabs
        v-model="currentTab"
        color="primary"
        align-tabs="start"
        density="compact"
        class="settings-tabs"
      >
        <v-tab
          v-for="(tab, index) in tabs"
          :key="index"
          :value="index"
          class="text-none font-weight-medium"
        >
          <v-icon :icon="tab.icon" size="18" class="mr-1" />
          {{ tab.title }}
        </v-tab>
      </v-tabs>

      <!-- 配置视窗 -->
      <v-window v-model="currentTab">
        <v-window-item v-for="(tab, index) in tabs" :key="index" :value="index">
          <v-container v-if="config" class="pa-4">
            
            <!-- 基础配置 -->
            <v-row v-if="index === 0" dense>
              <v-col cols="12" md="6">
                <v-card variant="flat" border class="settings-card h-100">
                  <v-card-text>
                    <div class="text-subtitle-2 font-weight-bold mb-4 d-flex align-center">
                      <v-icon icon="mdi-server" size="18" class="mr-2" color="primary" /> 服务核心
                    </div>
                    <v-row dense>
                      <v-col cols="12">
                        <v-select
                          v-model="config.log.level"
                          :items="logLevelOptions"
                          item-title="title"
                          item-value="value"
                          label="日志深度"
                          variant="outlined"
                          density="compact"
                        />
                      </v-col>
                      <v-col cols="12">
                        <v-text-field
                          v-model="config.server.listen_addr"
                          label="后端监听地址"
                          variant="outlined"
                          density="compact"
                          placeholder="0.0.0.0:3001"
                        />
                      </v-col>
                      <v-col cols="12">
                        <v-text-field
                          v-model="config.server.assets_path"
                          label="静态资源目录"
                          variant="outlined"
                          density="compact"
                        />
                      </v-col>
                    </v-row>
                  </v-card-text>
                </v-card>
              </v-col>
              
              <v-col cols="12" md="6">
                <v-card variant="flat" border class="settings-card h-100">
                  <v-card-text>
                    <div class="text-subtitle-2 font-weight-bold mb-4 d-flex align-center">
                      <v-icon icon="mdi-web" size="18" class="mr-2" color="primary" /> 网络代理
                    </div>
                    <v-switch
                      v-model="config.proxy.enabled"
                      label="启用全局代理"
                      color="primary"
                      density="compact"
                      inset
                      class="mb-2"
                    />
                    <v-row dense>
                      <v-col cols="12">
                        <v-text-field
                          v-model="config.proxy.http"
                          label="HTTP 代理"
                          variant="outlined"
                          density="compact"
                          :disabled="!config.proxy.enabled"
                        />
                      </v-col>
                      <v-col cols="12">
                        <v-text-field
                          v-model="config.proxy.https"
                          label="HTTPS 代理"
                          variant="outlined"
                          density="compact"
                          :disabled="!config.proxy.enabled"
                        />
                      </v-col>
                    </v-row>
                  </v-card-text>
                </v-card>
              </v-col>
              <v-col cols="12">
                <v-card variant="flat" border class="settings-card">
                  <v-card-text>
                    <v-text-field
                      v-model="config.server.database_url"
                      label="MySQL 数据库连接字符串"
                      variant="outlined"
                      density="compact"
                      prepend-inner-icon="mdi-database"
                    />
                  </v-card-text>
                </v-card>
              </v-col>
            </v-row>

            <!-- 界面个性化 -->
            <v-row v-if="index === 1" dense>
              <v-col cols="12" md="7">
                <v-card variant="flat" border class="settings-card mb-4">
                  <v-card-item title="显示偏好" subtitle="切换色彩基调" />
                  <v-card-text>
                    <v-btn-toggle
                      v-model="uiStore.state.themeMode"
                      color="primary"
                      mandatory
                      variant="tonal"
                      density="compact"
                      @update:model-value="uiStore.setThemeMode($event as 'light' | 'dark')"
                    >
                      <v-btn value="light" size="small">
                        <v-icon icon="mdi-white-balance-sunny" class="mr-2" />
                        明亮模式
                      </v-btn>
                      <v-btn value="dark" size="small">
                        <v-icon icon="mdi-weather-night" class="mr-2" />
                        深度暗黑
                      </v-btn>
                    </v-btn-toggle>
                  </v-card-text>
                </v-card>
                <v-card variant="flat" border class="settings-card">
                  <v-card-item title="品牌色定制" subtitle="自定义系统强调色" />
                  <v-card-text class="d-flex flex-wrap gap-4 align-center">
                    <v-color-picker
                      v-model="uiStore.state.primaryColor"
                      mode="hex"
                      hide-inputs
                      show-swatches
                      elevation="0"
                      @update:model-value="uiStore.setPrimaryColor($event)"
                    />
                    <div class="pa-4 bg-surface-variant rounded-lg">
                      <div class="text-caption mb-1">预览色值</div>
                      <code>{{ uiStore.state.primaryColor }}</code>
                    </div>
                  </v-card-text>
                </v-card>
              </v-col>
            </v-row>

            <!-- 下载器配置 (核心紧凑双列) -->
            <v-row v-if="index === 2" dense>
              <!-- AList 专属配置 (右侧或独立强调) -->
              <v-col cols="12">
                <v-card variant="flat" border class="settings-card alist-special-card mb-4">
                  <v-card-item>
                    <template v-slot:prepend>
                      <v-icon icon="mdi-cloud-outline" color="primary" />
                    </template>
                    <v-card-title class="text-subtitle-1">AList / OpenList 个人专属凭据</v-card-title>
                    <v-card-subtitle>此项配置随账户隔离，用于私有网盘调度</v-card-subtitle>
                  </v-card-item>
                  <v-card-text>
                    <v-row dense>
                      <v-col cols="12" md="6">
                        <v-text-field
                          v-model="userSettings.alist_url"
                          label="AList 服务地址"
                          variant="outlined"
                          density="compact"
                          placeholder="http://alist.example.com:5244"
                        />
                      </v-col>
                      <v-col cols="12" md="4">
                        <v-text-field
                          v-model="userSettings.alist_download_dir"
                          label="默认保存路径"
                          variant="outlined"
                          density="compact"
                        />
                      </v-col>
                      <v-col cols="12" md="8">
                        <v-text-field
                          v-model="userSettings.alist_public_url"
                          label="AList 公网访问地址 (用于远程播放)"
                          variant="outlined"
                          density="compact"
                          placeholder="https://openlist.wzx2002.icu"
                        />
                      </v-col>
                      <v-col cols="12" md="5">
                        <v-text-field
                          v-model="userSettings.alist_username"
                          label="登录用户名"
                          variant="outlined"
                          density="compact"
                        />
                      </v-col>
                      <v-col cols="12" md="7">
                        <v-text-field
                          v-model="userSettings.alist_password"
                          label="访问密码"
                          variant="outlined"
                          density="compact"
                          :type="showAlistPassword ? 'text' : 'password'"
                          :append-inner-icon="showAlistPassword ? 'mdi-eye' : 'mdi-eye-off'"
                          @click:append-inner="showAlistPassword = !showAlistPassword"
                        />
                      </v-col>
                    </v-row>
                  </v-card-text>
                </v-card>
              </v-col>

              <!-- qBittorrent & Transmission 并行 -->
              <v-col cols="12" md="6">
                <v-card variant="flat" border class="settings-card h-100">
                  <v-card-item title="qBittorrent" subtitle="本地/传统 BT 客户端" />
                  <v-card-text>
                    <v-switch v-model="config.downloader.qbittorrent.enabled" label="启用" color="primary" inset density="compact" />
                    <v-row dense>
                      <v-col cols="12">
                        <v-text-field v-model="config.downloader.qbittorrent.url" label="API 地址" variant="outlined" density="compact" />
                      </v-col>
                      <v-col cols="6">
                        <v-text-field v-model="config.downloader.qbittorrent.username" label="用户名" variant="outlined" density="compact" />
                      </v-col>
                      <v-col cols="6">
                        <v-text-field
                          v-model="config.downloader.qbittorrent.password"
                          label="密码"
                          variant="outlined"
                          density="compact"
                          :type="showQbPassword ? 'text' : 'password'"
                          :append-inner-icon="showQbPassword ? 'mdi-eye' : 'mdi-eye-off'"
                          @click:append-inner="showQbPassword = !showQbPassword"
                        />
                      </v-col>
                    </v-row>
                  </v-card-text>
                </v-card>
              </v-col>

              <v-col cols="12" md="6">
                <v-card variant="flat" border class="settings-card h-100">
                  <v-card-item title="Transmission" subtitle="轻量级种子下载" />
                  <v-card-text>
                    <v-switch v-model="config.downloader.transmission.enabled" label="启用" color="primary" inset density="compact" />
                    <v-row dense>
                      <v-col cols="12">
                        <v-text-field v-model="config.downloader.transmission.url" label="RPC 地址" variant="outlined" density="compact" />
                      </v-col>
                      <v-col cols="6">
                        <v-text-field v-model="config.downloader.transmission.username" label="用户名" variant="outlined" density="compact" />
                      </v-col>
                      <v-col cols="6">
                        <v-text-field
                          v-model="config.downloader.transmission.password"
                          label="密码"
                          variant="outlined"
                          density="compact"
                          :type="showTrPassword ? 'text' : 'password'"
                          :append-inner-icon="showTrPassword ? 'mdi-eye' : 'mdi-eye-off'"
                          @click:append-inner="showTrPassword = !showTrPassword"
                        />
                      </v-col>
                    </v-row>
                  </v-card-text>
                </v-card>
              </v-col>
            </v-row>

            <!-- 通知配置 -->
            <v-row v-if="index === 3" dense>
              <v-col cols="12" md="6">
                <v-card variant="flat" border class="settings-card h-100">
                  <v-card-item title="Telegram 机器人" subtitle="事件预警与推送通知" />
                  <v-card-text>
                    <v-switch v-model="config.notify.telegram.enabled" label="启用全局通知" color="primary" inset density="compact" />
                    <v-row dense>
                      <v-col cols="12">
                        <v-text-field v-model="config.notify.telegram.token" label="Bot Token" variant="outlined" density="compact" type="password" />
                      </v-col>
                      <v-col cols="12">
                        <v-text-field v-model="config.notify.telegram.chat_id" label="目标 Chat ID" variant="outlined" density="compact" />
                      </v-col>
                    </v-row>
                  </v-card-text>
                </v-card>
              </v-col>
            </v-row>

            <!-- 解析器配置 -->
            <v-row v-if="index === 4" dense>
               <v-col v-for="parser in parsers" :key="parser" cols="12" md="6">
                  <v-card variant="flat" border class="settings-card h-100">
                    <v-card-item :title="parser" />
                    <v-card-text>
                      <v-switch v-model="config.parser[parser].enabled" label="激活解析器" color="primary" inset density="compact" />
                      <v-row dense v-if="isLLMParser(parser)">
                         <v-col cols="12">
                            <v-text-field v-model="config.parser[parser].api_key" label="API Key" variant="outlined" density="compact" type="password" />
                         </v-col>
                         <v-col cols="12">
                            <v-text-field v-model="config.parser[parser].model" label="模型标识" variant="outlined" density="compact" />
                         </v-col>
                         <v-col cols="12">
                            <v-text-field v-model="config.parser[parser].base_url" label="API 地址 (Base URL)" variant="outlined" density="compact" />
                         </v-col>
                      </v-row>
                    </v-card-text>
                  </v-card>
               </v-col>
            </v-row>

            <!-- 元数据配置 -->
            <v-row v-if="index === 5" dense>
              <v-col cols="12" md="4">
                <v-card variant="flat" border class="settings-card h-100">
                  <v-card-item title="Mikan Project" subtitle="蜜柑计划 RSS 源" />
                  <v-card-text>
                    <v-text-field v-model="config.mikan.endpoint" label="镜像访问地址" variant="outlined" density="compact" />
                  </v-card-text>
                </v-card>
              </v-col>
              <v-col cols="12" md="4">
                <v-card variant="flat" border class="settings-card h-100">
                  <v-card-item title="Bangumi.tv" subtitle="中文受众首选元数据引擎" />
                  <v-card-text>
                    <v-text-field v-model="config.bangumi_tv.endpoint" label="API 地址" variant="outlined" density="compact" />
                    <v-text-field v-model="config.bangumi_tv.image_base_url" label="图片镜像" variant="outlined" density="compact" class="mt-2" />
                  </v-card-text>
                </v-card>
              </v-col>
              <v-col cols="12" md="4">
                <v-card variant="flat" border class="settings-card h-100">
                  <v-card-item title="TMDB" subtitle="全球影视数据库" />
                  <v-card-text>
                    <v-text-field v-model="config.tmdb.api_key" label="API Key" type="password" variant="outlined" density="compact" />
                    <v-text-field v-model="config.tmdb.base_url" label="API 地址" variant="outlined" density="compact" class="mt-2" />
                    <v-text-field v-model="config.tmdb.image_base_url" label="图片镜像" variant="outlined" density="compact" class="mt-2" />
                    <v-text-field v-model="config.tmdb.language" label="默认语言 (例如 zh-CN)" variant="outlined" density="compact" class="mt-2" />
                  </v-card-text>
                </v-card>
              </v-col>
            </v-row>

          </v-container>
        </v-window-item>
      </v-window>
    </v-card>
  </v-container>
</template>

<style scoped>
.settings-page {
  background-color: rgb(var(--v-theme-background));
  min-height: 100vh;
}

.settings-card {
  border-radius: 12px;
  background-color: rgb(var(--v-theme-surface));
  overflow: hidden;
}

.alist-special-card {
  border: 1px solid rgba(var(--v-theme-primary), 0.2);
  background: linear-gradient(135deg, rgba(var(--v-theme-primary), 0.02) 0%, transparent 100%);
}

.settings-tabs {
  background-color: rgb(var(--v-theme-surface));
}

.gap-2 { gap: 8px; }
.gap-4 { gap: 16px; }

:deep(.v-field__outline) {
  --v-field_outline-opacity: 0.12;
}

:deep(.v-label) {
  font-size: 0.85rem;
}
</style>

<style scoped>
.settings-page {
  background-color: rgb(var(--v-theme-background));
  min-height: 100%;
}

.v-card {
  border-radius: 12px;
  transition: transform 0.2s, box-shadow 0.2s;
  background: transparent;
}

.v-card:hover {
  transform: translateY(-2px);
  box-shadow: 0 4px 25px 0 rgba(var(--v-theme-on-surface), 0.1);
}

.settings-tabs {
  border-bottom: 1px solid rgba(var(--v-border-color), var(--v-border-opacity));
}

.settings-content {
  flex: 1;
  overflow-y: auto;
}

.v-card-item {
  padding: 20px;
}

.v-card-text {
  padding: 20px;
}

.v-divider {
  opacity: 0.08;
}

.v-row {
  margin: 0;
}

.v-col {
  padding: 12px;
}
</style> 