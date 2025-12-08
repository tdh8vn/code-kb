import { create } from 'zustand'
import { authApi, getErrorMessage } from '../lib/api'
import type { User, LoginRequest, RegisterRequest } from '../types/auth'

interface AuthState {
  user: User | null
  accessToken: string | null
  refreshToken: string | null
  isLoading: boolean
  error: string | null
  isAuthenticated: boolean
  isInitialized: boolean  // Track if auth state has been loaded from storage

  // Actions
  login: (data: LoginRequest) => Promise<void>
  register: (data: RegisterRequest) => Promise<void>
  logout: () => Promise<void>
  loadUserFromStorage: () => void
  clearError: () => void
}

export const useAuthStore = create<AuthState>((set, get) => ({
  user: null,
  accessToken: null,
  refreshToken: null,
  isLoading: false,
  error: null,
  isAuthenticated: false,
  isInitialized: false,

  /**
   * Login user
   */
  login: async (data: LoginRequest) => {
    set({ isLoading: true, error: null })
    try {
      const response = await authApi.login(data)

      // Store tokens and user in localStorage for persistence
      localStorage.setItem('access_token', response.access_token)
      localStorage.setItem('refresh_token', response.refresh_token)
      localStorage.setItem('user', JSON.stringify(response.user))

      set({
        user: response.user,
        accessToken: response.access_token,
        refreshToken: response.refresh_token,
        isAuthenticated: true,
        isLoading: false,
      })
    } catch (error) {
      const errorMessage = getErrorMessage(error)
      set({ error: errorMessage, isLoading: false })
      throw error
    }
  },

  /**
   * Register new user
   */
  register: async (data: RegisterRequest) => {
    set({ isLoading: true, error: null })
    try {
      const response = await authApi.register(data)

      // Store tokens and user in localStorage for persistence
      localStorage.setItem('access_token', response.access_token)
      localStorage.setItem('refresh_token', response.refresh_token)
      localStorage.setItem('user', JSON.stringify(response.user))

      set({
        user: response.user,
        accessToken: response.access_token,
        refreshToken: response.refresh_token,
        isAuthenticated: true,
        isLoading: false,
      })
    } catch (error) {
      const errorMessage = getErrorMessage(error)
      set({ error: errorMessage, isLoading: false })
      throw error
    }
  },

  /**
   * Logout user
   */
  logout: async () => {
    set({ isLoading: true })
    try {
      const refreshToken = get().refreshToken || localStorage.getItem('refresh_token')

      // Call logout API to blacklist tokens
      await authApi.logout(refreshToken ? { refresh_token: refreshToken } : undefined)
    } catch (error) {
      // Log error but continue with logout
      console.error('Logout API error:', error)
    } finally {
      // Clear all auth data
      localStorage.removeItem('access_token')
      localStorage.removeItem('refresh_token')
      localStorage.removeItem('user')

      set({
        user: null,
        accessToken: null,
        refreshToken: null,
        isAuthenticated: false,
        isLoading: false,
        error: null,
      })
    }
  },

  /**
   * Load user from localStorage on app start
   */
  loadUserFromStorage: () => {
    try {
      const userStr = localStorage.getItem('user')
      const accessToken = localStorage.getItem('access_token')
      const refreshToken = localStorage.getItem('refresh_token')

      if (userStr && accessToken) {
        const user = JSON.parse(userStr) as User
        set({
          user,
          accessToken,
          refreshToken,
          isAuthenticated: true,
          isInitialized: true,
        })
      } else {
        set({ isInitialized: true })
      }
    } catch (error) {
      console.error('Failed to load user from storage:', error)
      // Clear corrupted data
      localStorage.removeItem('user')
      localStorage.removeItem('access_token')
      localStorage.removeItem('refresh_token')
      set({ isInitialized: true })
    }
  },

  /**
   * Clear error message
   */
  clearError: () => {
    set({ error: null })
  },
}))
