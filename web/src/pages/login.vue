<script setup lang="ts">
import { ref, computed } from 'vue'
import { useRouter } from 'vue-router'
import { loginApi, registerApi } from '@/api/api'
import { useAuthStore } from '@/stores/auth'
import { useSnackbar } from '@/composables/useSnackbar'

const router = useRouter()
const authStore = useAuthStore()
const { showSnackbar } = useSnackbar()

const isLogin = ref(true)
const loading = ref(false)
const showPassword = ref(false)

const form = ref({
  username: '',
  password: '',
  confirmPassword: ''
})

const isFormValid = computed(() => {
  if (!form.value.username || !form.value.password) return false
  if (!isLogin.value && form.value.password !== form.value.confirmPassword) return false
  return true
})

const passwordMismatch = computed(() => {
  if (isLogin.value) return false
  if (!form.value.confirmPassword) return false
  return form.value.password !== form.value.confirmPassword
})

function toggleMode() {
  isLogin.value = !isLogin.value
  form.value.confirmPassword = ''
}

async function handleSubmit() {
  if (!isFormValid.value || loading.value) return

  loading.value = true
  try {
    const req = { username: form.value.username, password: form.value.password }
    const res = isLogin.value ? await loginApi(req) : await registerApi(req)

    authStore.setAuth(res.token, { user_id: res.user_id, username: res.username })

    showSnackbar({
      text: isLogin.value ? `欢迎回来，${res.username}！` : `注册成功，欢迎 ${res.username}！`,
      color: 'success',
      location: 'top right'
    })

    router.push('/')
  } catch {
    // handleError in api.ts already shows snackbar
  } finally {
    loading.value = false
  }
}
</script>

<template>
  <div class="login-page">
    <!-- 极轻动态背景 -->
    <div class="bg-gradient"></div>
    <div class="bg-orb orb-1"></div>
    <div class="bg-orb orb-2"></div>

    <div class="login-container">
      <!-- 品牌核心 (中心化) -->
      <div class="brand-header animate-fade-in-down">
        <div class="mascot-wrapper">
          <v-img 
            src="https://ob.wzx2002.icu/obsidian-copy/2026/04/20260413153348843.png" 
            height="100" 
            width="100" 
            class="mascot-img"
          />
        </div>
        <h1 class="brand-name-hollow mt-4">番剧市场趋势</h1>
        <div class="brand-tagline">TRENDS & INSIGHTS</div>
      </div>

      <!-- 登录卡片 -->
      <v-card class="auth-card animate-card-entrance" elevation="0">
        <div class="card-header pb-6">
          <h2 class="text-h5 font-weight-black">{{ isLogin ? '用户登录' : '开启新征程' }}</h2>
          <p class="text-caption opacity-60">请填写您的凭证以继续使用</p>
        </div>

        <v-form @submit.prevent="handleSubmit" class="auth-form">
          <div class="input-field-wrapper">
            <v-text-field
              v-model="form.username"
              variant="solo"
              flat
              density="comfortable"
              placeholder="请输入用户名"
              prepend-inner-icon="mdi-account-circle-outline"
              hide-details="auto"
              class="modern-input mb-4"
              rounded="pill"
            />
          </div>

          <div class="input-field-wrapper">
            <v-text-field
              v-model="form.password"
              :type="showPassword ? 'text' : 'password'"
              variant="solo"
              flat
              density="comfortable"
              placeholder="请输入密码"
              prepend-inner-icon="mdi-lock-open-outline"
              :append-inner-icon="showPassword ? 'mdi-eye-off-outline' : 'mdi-eye-outline'"
              @click:append-inner="showPassword = !showPassword"
              hide-details="auto"
              class="modern-input mb-4"
              rounded="pill"
            />
          </div>

          <transition name="expand">
            <div v-if="!isLogin" class="input-field-wrapper">
              <v-text-field
                v-model="form.confirmPassword"
                :type="showPassword ? 'text' : 'password'"
                variant="solo"
                flat
                density="comfortable"
                placeholder="请再次确认密码"
                prepend-inner-icon="mdi-lock-check-outline"
                :error="passwordMismatch"
                hide-details="auto"
                class="modern-input mb-4"
                rounded="pill"
              />
            </div>
          </transition>

          <v-btn
            type="submit"
            block
            size="x-large"
            :loading="loading"
            :disabled="!isFormValid"
            class="submit-pill mt-4"
            elevation="12"
          >
            {{ isLogin ? '立即登录' : '注册并加入' }}
          </v-btn>
        </v-form>

        <div class="auth-footer pt-8 text-center">
          <span class="text-caption opacity-50">{{ isLogin ? '还没有账户？' : '已经有账户了？' }}</span>
          <v-btn 
            variant="text" 
            density="compact" 
            class="toggle-link ml-1 font-weight-bold" 
            @click="toggleMode"
            color="primary"
          >
            {{ isLogin ? '快速注册' : '返回登录' }}
          </v-btn>
        </div>
      </v-card>
      
      <!-- 底部备案/版本 -->
      <div class="site-footer opacity-30 text-center mt-12 text-caption">
        TOPAZ ELITE EDITION • VERSION 2.0
      </div>
    </div>
  </div>
</template>

<style scoped>
.login-page {
  width: 100vw;
  height: 100vh;
  display: flex;
  align-items: center;
  justify-content: center;
  background-color: #f5f5f7;
  color: #1d1d1f !important;
  position: relative;
  overflow: hidden;
  font-family: 'Outfit', sans-serif;
}

/* 现代光晕背景 */
.bg-gradient {
  position: absolute;
  inset: 0;
  background: radial-gradient(circle at 50% 50%, rgba(195, 51, 74, 0.05) 0%, transparent 70%);
}

.bg-orb {
  position: absolute;
  border-radius: 50%;
  filter: blur(100px);
  z-index: 0;
  opacity: 0.6;
}

.orb-1 {
  width: 400px;
  height: 400px;
  background: rgba(223, 177, 109, 0.2);
  top: -100px;
  right: -50px;
  animation: float 10s infinite ease-in-out;
}

.orb-2 {
  width: 300px;
  height: 300px;
  background: rgba(195, 51, 74, 0.1);
  bottom: -50px;
  left: -50px;
  animation: float 8s infinite ease-in-out reverse;
}

@keyframes float {
  0%, 100% { transform: translate(0, 0); }
  50% { transform: translate(30px, 30px); }
}

.login-container {
  position: relative;
  z-index: 10;
  width: 100%;
  max-width: 420px;
  padding: 20px;
}

/* 品牌头部 */
.brand-header {
  text-align: center;
  margin-bottom: 48px;
}

.mascot-wrapper {
  display: inline-block;
  background: white;
  padding: 12px;
  border-radius: 30px;
  box-shadow: 0 10px 40px rgba(0,0,0,0.05);
  border: 1px solid rgba(223, 177, 109, 0.2);
}

.brand-name-hollow {
  font-size: 2.2rem;
  font-weight: 950;
  -webkit-text-stroke: 1.5px #C3334A;
  color: transparent;
  display: block;
  letter-spacing: -1px;
}

.brand-tagline {
  font-size: 0.7rem;
  font-weight: 800;
  letter-spacing: 0.3em;
  color: #C3334A;
  margin-top: 4px;
  opacity: 0.5;
}

/* 登录卡片 */
.auth-card {
  background: rgba(255, 255, 255, 0.8) !important;
  backdrop-filter: blur(20px);
  border-radius: 32px;
  padding: 40px;
  border: 1.5px solid rgba(223, 177, 109, 0.25) !important;
  box-shadow: 0 30px 60px rgba(0,0,0,0.08) !important;
  color: #1d1d1f !important;
}

.modern-input :deep(.v-field) {
  background: #ffffff !important;
  border: 1px solid rgba(223, 177, 109, 0.15) !important;
  transition: all 0.3s ease;
  font-weight: 500;
}

.modern-input :deep(.v-field--focused) {
  border-color: #C3334A !important;
  box-shadow: 0 4px 15px rgba(195, 51, 74, 0.1) !important;
}

/* 穿透 Vuetify 的内部层，强制修正输入框文字和图标颜色 */
.modern-input :deep(input),
.modern-input :deep(.v-field__input) {
  color: #1d1d1f !important;
}

.modern-input :deep(input::placeholder),
.modern-input :deep(.v-field__input::placeholder) {
  color: rgba(29, 29, 31, 0.5) !important;
  opacity: 1 !important;
}

.modern-input :deep(.v-icon) {
  color: #1d1d1f !important;
  opacity: 0.7 !important;
}

.submit-pill {
  background: #C3334A !important;
  color: white !important;
  height: 54px !important;
  border-radius: 50px !important;
  font-weight: 800 !important;
  letter-spacing: 0.05em !important;
  text-transform: none !important;
  transition: all 0.3s cubic-bezier(0.165, 0.84, 0.44, 1) !important;
}

.submit-pill:hover:not(:disabled) {
  transform: translateY(-2px);
  box-shadow: 0 8px 30px rgba(195, 51, 74, 0.4) !important;
}

.toggle-link {
  text-transform: none !important;
  letter-spacing: 0 !important;
  font-size: 0.85rem !important;
}

/* 动画库 */
.animate-fade-in-down {
  animation: fadeInDown 1s cubic-bezier(0.165, 0.84, 0.44, 1);
}

.animate-card-entrance {
  animation: cardEntrance 0.8s cubic-bezier(0.165, 0.84, 0.44, 1) forwards;
}

@keyframes fadeInDown {
  from { opacity: 0; transform: translateY(-20px); }
  to { opacity: 1; transform: translateY(0); }
}

@keyframes cardEntrance {
  from { opacity: 0; transform: translateY(40px) scale(0.95); }
  to { opacity: 1; transform: translateY(0) scale(1); }
}

.expand-enter-active, .expand-leave-active {
  transition: all 0.3s ease;
  max-height: 100px;
}
.expand-enter-from, .expand-leave-to {
  opacity: 0;
  max-height: 0;
  transform: translateY(-10px);
}

/* 响应式适配 */
@media (max-width: 480px) {
  .auth-card {
    padding: 30px 20px;
    border-radius: 24px;
  }
  .brand-name-hollow {
    font-size: 1.8rem;
  }
}
</style>
