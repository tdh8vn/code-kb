// Authentication types matching backend API

export interface User {
  id: string
  email: string
  created_at: string
  updated_at: string
}

export interface LoginRequest {
  email: string
  password: string
}

export interface RegisterRequest {
  email: string
  password: string
}

export interface AuthResponse {
  user: User
  access_token: string
  refresh_token: string
}

export interface RefreshTokenRequest {
  refresh_token: string
}

export interface RefreshTokenResponse {
  access_token: string
  refresh_token: string
}

export interface LogoutRequest {
  refresh_token?: string
}

export interface ApiError {
  error: string
  message?: string
  status?: number
}
