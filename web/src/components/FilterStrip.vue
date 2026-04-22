<template>
  <v-card variant="flat" border class="filter-strip rounded-xl pa-2 mb-4">
    <div class="d-flex align-center flex-wrap gap-x-6 gap-y-2 px-3">
      <!-- 时间筛选 -->
      <div class="filter-group d-flex align-center">
        <v-icon icon="mdi-calendar-clock" size="18" class="mr-2 text-primary" />
        <v-select
          v-model="internalYear"
          :items="yearOptions"
          variant="plain"
          density="compact"
          hide-details
          class="select-minimal year-select"
        />
        <v-divider vertical class="mx-2 my-2" />
        <v-select
          v-model="internalSeason"
          :items="seasonOptions"
          variant="plain"
          density="compact"
          hide-details
          class="select-minimal season-select"
        />
      </div>

      <v-divider vertical class="hide-mobile" />

      <!-- 体量筛选 (仅在提供选项时显示) -->
      <div v-if="showScale" class="filter-group d-flex align-center scale-filter">
        <span class="text-caption font-weight-bold mr-2 text-uppercase opacity-60">体量</span>
        <v-chip-group v-model="internalScale" mandatory selected-class="bg-primary text-white">
          <v-chip v-for="scale in scaleOptions" :key="scale.value" :value="scale.value" size="x-small" variant="tonal">
            {{ scale.label }}
          </v-chip>
        </v-chip-group>
      </div>

      <v-divider v-if="showScale" vertical class="hide-mobile" />

      <!-- 订阅状态筛选 (针对列表页) -->
      <div v-if="showStatus" class="filter-group d-flex align-center status-filter">
        <span class="text-caption font-weight-bold mr-2 text-uppercase opacity-60">状态</span>
        <v-chip-group v-model="internalStatus" mandatory selected-class="bg-primary text-white">
          <v-chip v-for="opt in statusOptions" :key="String(opt.value)" :value="opt.value" size="x-small" variant="tonal">
            {{ opt.title }}
          </v-chip>
        </v-chip-group>
      </div>

      <v-spacer class="hide-mobile" />

      <!-- 流派高级筛选器 -->
      <div v-if="availableGenres.length > 0" class="filter-group d-flex align-center">
        <v-menu :close-on-content-click="false">
          <template v-slot:activator="{ props }">
            <v-btn v-bind="props" variant="tonal" size="small" rounded="pill" prepend-icon="mdi-filter-variant" class="text-none">
              流派筛选 <v-badge v-if="internalGenres.length" :content="internalGenres.length" color="primary" inline />
            </v-btn>
          </template>
          <v-card min-width="320" class="pa-4 rounded-xl shadow-xl">
            <div class="text-subtitle-2 mb-3 font-weight-bold d-flex align-center">
               <v-icon icon="mdi-tag-multiple-outline" size="18" class="mr-2" /> 选择流派
            </div>
            <v-chip-group v-model="internalGenres" multiple column selected-class="bg-primary text-white">
              <v-chip v-for="genre in availableGenres" :key="genre" :value="genre" size="small" variant="outlined">
                {{ genre }}
              </v-chip>
            </v-chip-group>
            <v-divider class="my-3" />
            <div class="d-flex justify-end">
              <v-btn text="重置" size="small" variant="text" @click="internalGenres = []" />
            </div>
          </v-card>
        </v-menu>
      </div>
    </div>
  </v-card>
</template>

<script setup lang="ts">
import { computed } from 'vue'

interface Option {
  label: string;
  value: string;
}

interface StatusOption {
  title: string;
  value: any;
}

interface Props {
  year: number | string | null;
  season: string | null;
  yearOptions: any[];
  seasonOptions: any[];
  genres: string[];
  availableGenres?: string[];
  scale?: string;
  status?: any;
  showScale?: boolean;
  showStatus?: boolean;
}

const props = withDefaults(defineProps<Props>(), {
  availableGenres: () => [],
  showScale: true,
  showStatus: false,
  scale: 'all',
  status: null
})

const emit = defineEmits([
  'update:year', 
  'update:season', 
  'update:genres', 
  'update:scale',
  'update:status'
])

const internalYear = computed<number | string | null>({
  get: () => props.year,
  set: (val) => emit('update:year', val)
})

const internalSeason = computed<string | null>({
  get: () => props.season,
  set: (val) => emit('update:season', val)
})

const internalGenres = computed<string[]>({
  get: () => props.genres,
  set: (val) => emit('update:genres', val)
})

const internalScale = computed<string>({
  get: () => props.scale as string,
  set: (val) => emit('update:scale', val)
})

const internalStatus = computed<any>({
  get: () => props.status,
  set: (val) => emit('update:status', val)
})

const scaleOptions = [
  { label: '全部', value: 'all' },
  { label: '季番', value: 'seasonal' },
  { label: '半年番', value: 'half-year' },
  { label: '年番', value: 'yearly' }
]

const statusOptions = [
  { title: '全部', value: null },
  { title: '已订阅', value: 'Subscribed' },
  { title: '已完成', value: 'Downloaded' },
  { title: '未订阅', value: 'None' }
]
</script>

<style scoped>
.filter-strip {
  background: rgba(var(--v-theme-surface), 0.4) !important;
  border: 1px solid rgba(223, 177, 109, 0.2) !important; /* 托帕金边 */
  transition: all 0.3s ease;
  backdrop-filter: blur(12px);
}

.filter-strip:hover {
  background: rgba(var(--v-theme-surface), 0.6) !important;
  border-color: rgba(223, 177, 109, 0.4) !important;
}

.select-minimal {
  width: auto;
  min-width: 90px;
}

.select-minimal :deep(.v-field__input) {
  padding: 0;
  min-height: unset;
  font-size: 0.875rem;
  font-weight: 700;
  color: rgb(var(--v-theme-primary));
}

.select-minimal :deep(.v-field__append-inner) {
  padding-top: 0;
  opacity: 0.5;
}

.gap-x-6 { column-gap: 24px; }
.gap-y-2 { row-gap: 8px; }

@media (max-width: 960px) {
  .hide-mobile { display: none !important; }
}
</style>
