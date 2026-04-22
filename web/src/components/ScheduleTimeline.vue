<script setup lang="ts">
import { ref, computed, onMounted } from 'vue'
import { fetchBangumiList, getBangumiEpisodes } from '@/api/api'
import { type Bangumi, SubscribeStatus, State } from '@/api/model'
import { useRouter } from 'vue-router'

const router = useRouter()
const loading = ref(true)
const subscribedBangumis = ref<Bangumi[]>([])
const latestProgress = ref<Record<number, { downloaded: number; total: number }>>({})

// 星期定义 (0 为周日，1-6 为周一至周六)
const weekdays = [
  { label: '周一', value: 1 },
  { label: '周二', value: 2 },
  { label: '周三', value: 3 },
  { label: '周四', value: 4 },
  { label: '周五', value: 5 },
  { label: '周六', value: 6 },
  { label: '周日', value: 0 },
]

const today = new Date().getDay()

// 按星期分组番剧
const bangumiGroups = computed(() => {
  const groups: Record<number, Bangumi[]> = {
    1: [], 2: [], 3: [], 4: [], 5: [], 6: [], 0: []
  }
  subscribedBangumis.value.forEach(bgm => {
    if (bgm.air_week !== undefined) {
      groups[bgm.air_week].push(bgm)
    }
  })
  return groups
})

// 加载数据
async function loadData() {
  loading.value = true
  try {
    // 1. 先拉取所有已订阅的番剧
    const result = await fetchBangumiList({
      offset: 0,
      limit: 100, // 假设订阅数不会超过 100
      status: SubscribeStatus.Subscribed
    })
    subscribedBangumis.value = result.list

    // 2. 异步并行拉取每个番剧的进度
    await Promise.all(subscribedBangumis.value.map(async (bgm) => {
      try {
        const episodes = await getBangumiEpisodes(bgm.id)
        const downloadedCount = episodes.filter(ep => ep.download_state === State.Downloaded).length
        latestProgress.value[bgm.id] = {
          downloaded: downloadedCount,
          total: bgm.ep_count || episodes.length
        }
      } catch (e) {
        console.error(`加载番剧 ${bgm.id} 进度失败`, e)
      }
    }))
  } finally {
    loading.value = false
  }
}

function goToDetail(id: number) {
  router.push({ name: 'detail', params: { id } })
}

onMounted(() => {
  loadData()
})
</script>

<template>
  <div class="schedule-timeline py-4">
    <div class="schedule-header d-flex align-center justify-space-between mb-6">
      <div>
        <h2 class="text-h5 font-weight-bold d-flex align-center">
          <v-icon icon="mdi-calendar-clock" color="primary" class="me-2" />
          本季放送表
        </h2>
        <div class="text-caption text-medium-emphasis mt-1">追番看板：实时监控订阅剧集更新状态</div>
      </div>
      <v-btn
        variant="text"
        size="small"
        color="primary"
        prepend-icon="mdi-refresh"
        :loading="loading"
        @click="loadData"
      >
        刷新状态
      </v-btn>
    </div>

    <!-- 7列响应式网格 -->
    <div class="timeline-grid">
      <div
        v-for="day in weekdays"
        :key="day.value"
        class="day-column"
        :class="{ 'is-today': day.value === today }"
      >
        <div class="day-header py-2 px-3 d-flex align-center justify-space-between">
          <span class="day-label font-weight-bold">{{ day.label }}</span>
          <v-chip v-if="day.value === today" color="primary" size="x-small" variant="flat">今天</v-chip>
        </div>

        <div class="day-content pa-2">
          <div v-if="bangumiGroups[day.value].length === 0" class="no-bangumi text-center py-8">
            <v-icon icon="mdi-calendar-blank" size="32" class="mb-2 opacity-20" />
            <div class="text-caption opacity-50">今日无番</div>
          </div>
          
          <div v-else class="bangumi-cards-stack">
            <v-hover v-for="bgm in bangumiGroups[day.value]" :key="bgm.id" v-slot:default="{ isHovering, props }">
              <v-card
                v-bind="props"
                class="bgm-mini-card mb-3"
                :elevation="isHovering ? 8 : 2"
                @click="goToDetail(bgm.id)"
              >
                <v-img
                  :src="bgm.poster_image_url"
                  height="160"
                  cover
                  class="bgm-poster"
                >
                  <template v-slot:placeholder>
                    <div class="d-flex align-center justify-center fill-height bg-surface-variant">
                      <v-progress-circular indeterminate size="20" />
                    </div>
                  </template>
                  <div class="poster-overlay d-flex flex-column justify-end pa-2">
                    <div class="bgm-title text-subtitle-2 font-weight-bold text-truncate text-white">
                      {{ bgm.name }}
                    </div>
                    <div v-if="latestProgress[bgm.id]" class="bgm-progress mt-1">
                      <div class="d-flex justify-space-between text-overline text-white opacity-90">
                        <span>已就绪</span>
                        <span>{{ latestProgress[bgm.id].downloaded }} / {{ latestProgress[bgm.id].total }}</span>
                      </div>
                      <v-progress-linear
                        :model-value="(latestProgress[bgm.id].downloaded / latestProgress[bgm.id].total) * 100"
                        color="primary"
                        height="4"
                        rounded
                        class="mt-1"
                      />
                    </div>
                  </div>
                </v-img>
              </v-card>
            </v-hover>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.timeline-grid {
  display: grid;
  grid-template-columns: repeat(7, minmax(0, 1fr));
  gap: 12px;
  width: 100%;
}

.day-column {
  background: rgba(var(--v-theme-surface), 0.4);
  border-radius: 12px;
  border: 1px solid rgba(var(--v-border-color), 0.05);
  transition: all 0.3s ease;
  min-height: 200px;
}

.day-column.is-today {
  background: rgba(var(--v-theme-primary), 0.05);
  border: 1px solid rgba(var(--v-theme-primary), 0.3);
  box-shadow: 0 0 15px rgba(var(--v-theme-primary), 0.1);
  position: relative;
  animation: breathing 3s infinite ease-in-out;
}

@keyframes breathing {
  0% { box-shadow: 0 0 5px rgba(var(--v-theme-primary), 0.1); border-color: rgba(var(--v-theme-primary), 0.2); }
  50% { box-shadow: 0 0 20px rgba(var(--v-theme-primary), 0.25); border-color: rgba(var(--v-theme-primary), 0.5); }
  100% { box-shadow: 0 0 5px rgba(var(--v-theme-primary), 0.1); border-color: rgba(var(--v-theme-primary), 0.2); }
}

.day-header {
  border-bottom: 1px solid rgba(var(--v-border-color), 0.1);
  background: rgba(var(--v-theme-surface), 0.6);
  border-top-left-radius: 12px;
  border-top-right-radius: 12px;
}

.day-label {
  font-size: 0.9rem;
  opacity: 0.8;
}

.is-today .day-label {
  color: rgb(var(--v-theme-primary));
  opacity: 1;
}

.bgm-mini-card {
  border-radius: 8px;
  overflow: hidden;
  cursor: pointer;
  transition: transform 0.3s ease;
}

.bgm-mini-card:hover {
  transform: translateY(-4px);
}

.bgm-poster {
  position: relative;
}

.poster-overlay {
  height: 100%;
  background: linear-gradient(0deg, rgba(0,0,0,0.85) 0%, rgba(0,0,0,0.2) 50%, rgba(0,0,0,0) 100%);
}

.bgm-title {
  text-shadow: 0 1px 4px rgba(0,0,0,0.5);
  width: 100%;
}

/* 响应式适配 */
@media (max-width: 1400px) {
  .timeline-grid {
    grid-template-columns: repeat(4, minmax(0, 1fr));
  }
}

@media (max-width: 960px) {
  .timeline-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}

@media (max-width: 600px) {
  .timeline-grid {
    display: flex;
    overflow-x: auto;
    padding-bottom: 16px;
    gap: 16px;
    scroll-snap-type: x mandatory;
  }
  
  .day-column {
    min-width: 280px;
    scroll-snap-align: start;
  }
}

.no-bangumi .v-icon {
  opacity: 0.1;
}

.opacity-50 {
  opacity: 0.5;
}

.opacity-90 {
  opacity: 0.9;
}
</style>
