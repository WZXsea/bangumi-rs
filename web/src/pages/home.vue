<template>
  <div class="home-wrapper">
    <div class="content-section">
      <!-- 粘性头栏 (Sticky Header) -->
      <div class="sticky-header">
          <div class="d-flex align-center justify-space-between mb-4 header-top-row">
            <!-- 品牌标识 (放大) -->
            <div class="d-flex align-center brand-area">
              <v-img src="https://ob.wzx2002.icu/obsidian-copy/2026/04/20260413153348843.png" height="44" width="44" class="mr-3" />
              <div class="brand-text d-flex flex-column">
                <span class="brand-name-hollow tracking-tighter line-height-1">番剧市场趋势</span>
                <span class="text-caption font-weight-bold tracking-widest text-primary opacity-80" style="margin-top: -4px;">TOPAZ ELITE EDITION</span>
              </div>
            </div>
            
            <!-- 核心居中搜索 (回归大布局) -->
            <div class="search-main-container mx-8">
              <v-text-field
                v-model="searchQuery"
                density="comfortable"
                hide-details
                prepend-inner-icon="mdi-magnify"
                placeholder="搜索你感兴趣的内容..."
                variant="solo"
                flat
                class="search-premium-field"
                rounded="pill"
                @keyup.enter="handleMikanSearch"
                clearable
                @click:clear="clearSearch"
                :loading="searching"
              />
            </div>

            <div class="header-actions d-flex align-center">
              <v-btn icon size="small" variant="text" @click="handleRefresh" :loading="refreshing" class="mr-3">
                <v-icon size="20">mdi-refresh</v-icon>
                <v-tooltip activator="parent" location="bottom">刷新放送列表</v-tooltip>
              </v-btn>
              <v-btn-toggle v-model="displayMode" mandatory variant="tonal" density="compact" rounded="pill" color="primary" class="display-toggle">
                <v-btn value="tabs" icon="mdi-view-day-outline" size="small" class="px-2" />
                <v-btn value="timeline" icon="mdi-view-week-outline" size="small" class="px-2" />
              </v-btn-toggle>
            </div>
          </div>

          <!-- 潮流筛选条 (组件化) -->
          <FilterStrip
            v-model:year="selectedYear"
            v-model:season="selectedSeason"
            v-model:scale="selectedScale"
            v-model:genres="selectedGenres"
            :yearOptions="yearOptions"
            :seasonOptions="seasonOptions"
            :availableGenres="availableGenres"
          />

          <!-- 星期导航 (仅单日视角显示) -->
          <v-tabs v-if="displayMode === 'tabs' && !showSearchResults" v-model="selectedWeekday" color="primary" align-tabs="center" density="compact" class="weekday-header-tabs mb-4">
            <v-tab v-for="tab in weekTabs" :key="tab.value" :value="tab.value" class="text-none">
              {{ tab.label }}
            </v-tab>
          </v-tabs>
        </div>

        <!-- 动态视图区域 -->
        <main class="results-main">
          <!-- 搜索结果视图 -->
          <template v-if="showSearchResults">
             <div class="results-header d-flex align-center mb-6 px-2">
               <v-btn icon="mdi-arrow-left" variant="text" @click="clearSearch" class="mr-2" />
               <h3 class="text-h6 font-weight-bold">
                 <v-icon icon="mdi-magnify" size="20" class="mr-1 opacity-50" />
                 “{{ searchQuery }}” 的搜索结果
               </h3>
               <v-spacer />
               <span class="text-caption opacity-60">{{ searchResults.length }} 个相关番剧</span>
             </div>

             <div v-if="searching" class="d-flex justify-center align-center py-16">
               <v-progress-circular indeterminate color="primary" size="64" width="6" />
             </div>
             
             <div v-else-if="searchResults.length === 0" class="empty-state text-center py-16">
                <v-icon icon="mdi-magnify-close" size="64" class="mb-4 opacity-20" />
                <div class="text-h6 opacity-60">未找到相关内容</div>
                <v-btn variant="text" @click="clearSearch" class="mt-2">返回今日放送</v-btn>
             </div>

             <div v-else class="media-grid">
               <div v-for="result in searchResults" :key="result.id" class="media-card-wrapper">
                 <v-card 
                    class="search-result-modern-card" 
                    border 
                    elevation="0"
                    @click="handleSearchResultClick(result)"
                  >
                   <v-img :src="result.image_url" height="320" cover>
                     <div class="modern-card-overlay pa-4 d-flex flex-column justify-space-between fill-height">
                       <div class="d-flex justify-end">
                         <v-btn icon="mdi-plus" color="primary" elevation="2" @click.stop="handleSearchResultClick(result)" :loading="addingBangumi[result.id]" />
                       </div>
                       <div class="modern-card-infobox rounded-lg pa-3">
                          <div class="text-subtitle-2 font-weight-black text-white text-truncate">{{ result.title }}</div>
                          <div class="d-flex align-center gap-2 mt-1">
                            <v-btn :href="`https://bgm.tv/subject/${result.bangumi_tv_id}`" target="_blank" variant="text" density="compact" size="x-small" class="text-white px-0 text-none opacity-80" v-if="result.bangumi_tv_id">BgmTV #{{ result.bangumi_tv_id }}</v-btn>
                          </div>
                       </div>
                     </div>
                   </v-img>
                 </v-card>
               </div>
             </div>
          </template>

          <!-- 放送时间轴/Tab视图 -->
          <template v-else>
            <ScheduleTimeline v-if="displayMode === 'timeline'" />
            <div v-else>
              <div v-if="loading" class="d-flex justify-center align-center py-16">
                <v-progress-circular indeterminate color="primary" />
              </div>
              <div v-else class="media-grid">
                <div v-for="item in filteredCalendarItems" :key="item.id" class="media-card-wrapper">
                  <MediaCard :item="item" />
                </div>
              </div>
            </div>
          </template>
        </main>
      </div>

      <!-- 添加刷新对话框 -->
      <RefreshDialog
        v-model="showRefreshDialog"
        @confirm="handleRefreshConfirm"
      />
    </div>
</template>

<script setup lang="ts">
import { ref, onMounted, computed, watch } from 'vue'
import { fetchCalendar, refreshCalendar, searchBangumiAtMikan, addBangumi } from '@/api/api'
import { type Bangumi, type MikanSearchResultItem, type AddBangumiParams } from '@/api/model'
import MediaCard from '@/components/MediaCard.vue'
import FilterStrip from '@/components/FilterStrip.vue'
import RefreshDialog from '@/components/RefreshDialog.vue'
import ScheduleTimeline from '@/components/ScheduleTimeline.vue'
import { useSnackbar } from '@/composables/useSnackbar'
import { useSeason } from '@/stores/season'
import { useRouter } from 'vue-router'

const { showSnackbar } = useSnackbar()
// 使用season store
const { 
  state: seasonState, 
  yearOptions, 
  seasonOptions, 
  setYear, 
  setSeason, 
  getCalendarSeason, 
  initializeSeasonInfo 
} = useSeason()

// 将本地状态映射到store状态
const selectedYear = computed({
  get: () => seasonState.selectedYear,
  set: (value) => setYear(value)
})

const selectedSeason = computed({
  get: () => seasonState.selectedSeason,
  set: (value) => setSeason(value)
})

const selectedWeekday = ref(String(new Date().getDay()))
const calendarItems = ref<Bangumi[]>([])
const loading = ref(false)
const refreshing = ref(false)
const error = ref('')

// 添加刷新对话框状态
const showRefreshDialog = ref(false)

// 视图展示模式
const displayMode = ref(localStorage.getItem('home_display_mode') || 'tabs')

// 监听模式变化并保存
watch(displayMode, (newMode) => {
  localStorage.setItem('home_display_mode', newMode)
})

// 搜索相关状态
const searchQuery = ref('')
const searchResults = ref<MikanSearchResultItem[]>([])
const searching = ref(false)
const searchError = ref('')
const hasSearched = ref(false)
const showSearchResults = computed(() => searchQuery.value.trim() !== '' && hasSearched.value)

// 交互视觉状态已移除 (Hero Section removed)

const filteredCalendarItems = computed(() => {
  let items = calendarItems.value
  
  // 1. 周几规律过滤
  if (selectedWeekday.value !== '-1') {
    items = items.filter(item => item.air_week === parseInt(selectedWeekday.value))
  }

  // 2. 流派过滤 (AND)
  if (selectedGenres.value.length > 0) {
    items = items.filter(item => {
      const itemGenres = item.genres ? JSON.parse(item.genres) : []
      return selectedGenres.value.every(g => itemGenres.includes(g))
    })
  }

  // 3. 关键词过滤 (OR)
  if (selectedKeywords.value.length > 0) {
    items = items.filter(item => {
      const itemKeywords = item.keywords ? JSON.parse(item.keywords) : []
      return selectedKeywords.value.some(k => itemKeywords.includes(k))
    })
  }

  // 4. 体量过滤 (新增)
  if (selectedScale.value !== 'all') {
    items = items.filter(item => {
      const ep = item.ep_count || 0
      if (selectedScale.value === 'seasonal') return ep > 0 && ep <= 13
      if (selectedScale.value === 'half-year') return ep > 13 && ep <= 26
      if (selectedScale.value === 'yearly') return ep > 26
      return true
    })
  }

  // 5. 关键词搜索过滤 (本地即时过滤 - 始终生效)
  if (searchQuery.value.trim() !== '') {
    const q = searchQuery.value.toLowerCase().trim()
    items = items.filter(item => 
      item.name.toLowerCase().includes(q) || 
      (item.genres && item.genres.toLowerCase().includes(q))
    )
  }

  return items
})

// 筛选系统逻辑
const selectedGenres = ref<string[]>([])
const selectedKeywords = ref<string[]>([])
const selectedScale = ref('all')

const scaleOptions = [
  { label: '全部体量', value: 'all' },
  { label: '季番', value: 'seasonal' },
  { label: '半年番', value: 'half-year' },
  { label: '年番', value: 'yearly' }
]

// 提取所有可用的流派 (从当前数据集中动态解析)
const availableGenres = computed(() => {
  const genres = new Set<string>()
  calendarItems.value.forEach(item => {
    if (item.genres) {
      try {
        const parsed = JSON.parse(item.genres)
        if (Array.isArray(parsed)) parsed.forEach(g => genres.add(g))
      } catch { /* ignore */ }
    }
  })
  return Array.from(genres).sort()
})

// 提取所有可用的关键词
const availableKeywords = computed(() => {
  const keywords = new Set<string>()
  calendarItems.value.forEach(item => {
    if (item.keywords) {
      try {
        const parsed = JSON.parse(item.keywords)
        if (Array.isArray(parsed)) parsed.forEach(k => keywords.add(k))
      } catch { /* ignore */ }
    }
  })
  return Array.from(keywords).sort()
})

const loadCalendarData = async () => {
  loading.value = true
  error.value = ''
  try {
    const season = getCalendarSeason();
    calendarItems.value = await fetchCalendar(season || '')
  } catch (e) {
    error.value = e instanceof Error ? e.message : '获取数据失败'
  } finally {
    loading.value = false
  }
}

// 修改刷新按钮点击处理函数，显示刷新对话框
const handleRefresh = async () => {
  showRefreshDialog.value = true
}

// 添加刷新确认处理函数
const handleRefreshConfirm = async (force: boolean) => {
  refreshing.value = true
  try {
    const season = getCalendarSeason();
    await refreshCalendar(season || '', force)
    await loadCalendarData()
    showSnackbar({
      text: '已经加入刷新队列',
      color: 'success',
      location: 'top right',
      timeout: 3000
    })
  } catch (e) {
    // 错误已经在 API 层处理
  } finally {
    refreshing.value = false
    // 关闭对话框
    showRefreshDialog.value = false
  }
}

// 添加 router
const router = useRouter()

// 添加加载状态
const addingBangumi = ref<Record<number, boolean>>({})

// 全网搜索处理函数 (Mikan API)
const handleMikanSearch = async () => {
  if (!searchQuery.value.trim()) return
  
  searching.value = true
  searchError.value = ''
  hasSearched.value = true
  
  try {
    searchResults.value = await searchBangumiAtMikan(searchQuery.value.trim())
  } catch (e) {
    searchError.value = e instanceof Error ? e.message : '搜索失败'
    searchResults.value = []
  } finally {
    searching.value = false
  }
}

// 清除搜索结果
const clearSearch = () => {
  searchQuery.value = ''
  searchResults.value = []
  searchError.value = ''
  hasSearched.value = false
  // 不自动返回 Hero 态，除非用户手动点击 Logo
}

// 处理搜索结果点击
const handleSearchResultClick = async (result: MikanSearchResultItem) => {
  // 设置加载状态
  addingBangumi.value[result.id] = true
  
  try {
    // 准备添加番剧的参数
    const params: AddBangumiParams = {
      title: result.title,
      mikan_id: result.id,
      bgm_tv_id: result.bangumi_tv_id || null
    }
    
    // 调用添加番剧接口
    const bangumiId = await addBangumi(params)
    
    // 显示成功提示
    showSnackbar({
      text: '添加成功，正在跳转...',
      color: 'success',
      location: 'top right',
      timeout: 2000
    })
    
    // 跳转到详情页
    router.push({
      name: 'detail',
      params: { id: bangumiId }
    })
  } catch (e) {
    // 错误已经在 API 层处理，这里不需要额外处理
  } finally {
    // 清除加载状态
    delete addingBangumi.value[result.id]
  }
}

// 监听年份变化
watch(selectedYear, () => {
  loadCalendarData();
});

// 监听季节变化
watch(selectedSeason, () => {
  loadCalendarData();
});

// 星期标签配置
const weekTabs = [
  { label: '全部', value: '-1' },
  { label: '周一', value: '1' },
  { label: '周二', value: '2' },
  { label: '周三', value: '3' },
  { label: '周四', value: '4' },
  { label: '周五', value: '5' },
  { label: '周六', value: '6' },
  { label: '周日', value: '0' }
]

onMounted(async () => {
  // 初始化季节信息
  await initializeSeasonInfo();
  // 加载番剧列表
  loadCalendarData()
})
</script>

<style scoped>
.home-wrapper {
  max-width: 1600px;
  margin: 0 auto;
  padding: 0 24px;
  min-height: calc(100vh - 64px);
  position: relative;
}

/* 1. 英雄态交互样式 (Hero Section) */
.hero-section {
  height: min(80vh, 800px);
  text-align: center;
  z-index: 1;
}

.hero-logo h1 {
  letter-spacing: -3px;
  line-height: 1;
  background: linear-gradient(135deg, rgb(var(--v-theme-on-surface)) 0%, rgb(var(--v-theme-primary)) 100%);
  -webkit-background-clip: text;
  -webkit-text-fill-color: transparent;
}

.hero-search-container {
  width: 100%;
  max-width: 680px;
  animation: fadeInUp 0.8s cubic-bezier(0.16, 1, 0.3, 1);
}

.hero-search-field :deep(.v-field) {
  box-shadow: 0 20px 50px rgba(0, 0, 0, 0.15) !important;
  transition: all 0.4s cubic-bezier(0.4, 0, 0.2, 1);
  border: 1px solid rgba(var(--v-border-color), 0.1) !important;
  background: rgba(var(--v-theme-surface), 0.9) !important;
  backdrop-filter: blur(12px);
}

.hero-search-field :deep(.v-field--focused) {
  box-shadow: 0 30px 60px rgba(var(--v-theme-primary), 0.25) !important;
  transform: translateY(-4px) scale(1.01);
  border-color: rgba(var(--v-theme-primary), 0.5) !important;
}

.search-kbd {
  background: rgba(var(--v-theme-on-surface), 0.05);
  border: 1px solid rgba(var(--v-border-color), 0.1);
  border-radius: 6px;
  padding: 2px 8px;
  font-size: 0.75rem;
  font-family: inherit;
  font-weight: 700;
  opacity: 0.6;
}

/* 2. 吸顶持久页眉 (Sticky Header) */
.sticky-header {
  position: sticky;
  top: 0;
  z-index: 1000;
  background: rgba(var(--v-theme-background), 0.85);
  backdrop-filter: blur(24px);
  -webkit-backdrop-filter: blur(24px);
  padding: 12px 0 12px;
  margin: 0 -12px;
  padding-left: 12px;
  padding-right: 12px;
  border-bottom: 2px solid rgba(223, 177, 109, 0.15); /* 托帕金边 */
}

.brand-text {
  line-height: 1;
}

.brand-text .tracking-widest {
  letter-spacing: 0.1em !important;
  font-size: 0.65rem;
}

.search-main-container {
  flex: 1;
  max-width: 600px;
}

.search-premium-field :deep(.v-field) {
  border-radius: 50px !important;
  background: rgba(var(--v-theme-on-surface), 0.04) !important;
  border: 1.5px solid rgba(223, 177, 109, 0.2) !important; /* 流金微边 */
  transition: all 0.3s ease;
  height: 48px;
}

.search-premium-field :deep(.v-field--focused) {
  border-color: rgb(var(--v-theme-primary)) !important;
  background: rgba(var(--v-theme-on-surface), 0.08) !important;
  box-shadow: 0 4px 20px rgba(var(--v-theme-primary), 0.15) !important;
}

.header-actions {
  display: flex;
  align-items: center;
  min-width: fit-content;
}

.display-toggle {
  background: rgba(var(--v-theme-on-surface), 0.05) !important;
  border: 1px solid rgba(var(--v-border-color), 0.1);
  height: 32px !important;
}

.display-toggle :deep(.v-btn) {
  height: 32px !important;
  min-width: 36px !important;
}

.header-top-row {
  height: auto;
  min-height: 56px;
}

/* 4. 现代媒体网格 (Media Grid) */
.media-grid {
  display: grid;
  gap: 28px;
  grid-template-columns: repeat(auto-fill, minmax(210px, 1fr));
  padding-bottom: 60px;
  animation: fadeIn 0.6s ease;
}

/* 5. 搜索结果卡片 (Modern Search Results) */
.search-result-modern-card {
  border-radius: 20px;
  overflow: hidden;
  transition: all 0.4s cubic-bezier(0.165, 0.84, 0.44, 1);
  cursor: pointer;
  background: transparent !important;
  border: 1px solid rgba(223, 177, 109, 0.1) !important;
}

.search-result-modern-card:hover {
  transform: translateY(-8px) scale(1.02);
  box-shadow: 0 20px 40px rgba(0,0,0,0.3);
  border-color: rgba(223, 177, 109, 0.4) !important;
}

.modern-card-overlay {
  background: linear-gradient(to top, rgba(0,0,0,0.9) 0%, rgba(0,0,0,0.4) 40%, transparent 100%);
  transition: opacity 0.3s ease;
}

.modern-card-infobox {
  background: rgba(255, 255, 255, 0.1);
  backdrop-filter: blur(12px);
  -webkit-backdrop-filter: blur(12px);
  border: 1px solid rgba(255, 255, 255, 0.15);
  box-shadow: 0 4px 15px rgba(0,0,0,0.2);
}

/* 6. 星期导航页签 */
.weekday-header-tabs {
  height: 44px;
}

.weekday-header-tabs :deep(.v-tabs-slider) {
  height: 3px;
  border-radius: 3px;
}

.weekday-header-tabs :deep(.v-tab) {
  text-transform: none;
  font-weight: 700;
  letter-spacing: 0;
  font-size: 0.9rem;
  opacity: 0.5;
}

.weekday-header-tabs :deep(.v-tab--selected) {
  opacity: 1;
}

/* 辅助样式 */
.brand-name-hollow {
  font-size: 1.25rem;
  font-weight: 950;
  -webkit-text-stroke: 1.2px rgb(var(--v-theme-primary));
  color: transparent;
  display: inline-block;
  line-height: 1;
  text-transform: uppercase;
}

.tracking-tighter { letter-spacing: -0.02em; }
.gap-x-6 { column-gap: 24px; }
.gap-y-2 { row-gap: 8px; }

@keyframes fadeInUp {
  from { opacity: 0; transform: translateY(20px); }
  to { opacity: 1; transform: translateY(0); }
}

@keyframes fadeIn {
  from { opacity: 0; }
  to { opacity: 1; }
}

@media (max-width: 960px) {
  .hero-logo h1 { font-size: 2.75rem !important; }
  .hide-mobile { display: none !important; }
  .search-compact-container { margin: 0 12px; }
}
</style>
