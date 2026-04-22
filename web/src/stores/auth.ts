import { reactive, computed } from 'vue'

const TOKEN_KEY = 'bangumi_token'
const USER_KEY = 'bangumi_user'

export interface UserInfo {
  user_id: number
  username: string
}

interface AuthState {
  token: string | null
  user: UserInfo | null
}

const state = reactive<AuthState>({
  token: localStorage.getItem(TOKEN_KEY),
  user: (() => {
    try {
      const raw = localStorage.getItem(USER_KEY)
      return raw ? JSON.parse(raw) : null
    } catch {
      return null
    }
  })()
})

export const useAuthStore = () => {
  const isAuthenticated = computed(() => !!state.token)
  const username = computed(() => state.user?.username ?? '')

  function setAuth(newToken: string, userInfo: UserInfo) {
    state.token = newToken
    state.user = userInfo
    localStorage.setItem(TOKEN_KEY, newToken)
    localStorage.setItem(USER_KEY, JSON.stringify(userInfo))
  }

  function logout() {
    state.token = null
    state.user = null
    localStorage.removeItem(TOKEN_KEY)
    localStorage.removeItem(USER_KEY)
  }

  return {
    state,
    isAuthenticated,
    username,
    setAuth,
    logout,
  }
}
