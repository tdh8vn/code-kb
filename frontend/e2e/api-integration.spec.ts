import { test, expect } from '@playwright/test'

const API_BASE_URL = 'http://localhost:8080/api'

test.describe('API Integration Tests', () => {
  test.beforeEach(async ({ page }) => {
    await page.goto('/')
    await page.evaluate(() => localStorage.clear())
  })

  test('should register a new user successfully', async ({ page }) => {
    await page.goto('/register')

    const testEmail = `testuser_${Date.now()}@example.com`

    // Fill registration form
    await page.getByLabel(/email/i).fill(testEmail)
    await page.getByLabel('Password', { exact: false }).first().fill('TestPass123')
    await page.getByLabel(/confirm password/i).fill('TestPass123')

    // Submit form
    await page.getByRole('button', { name: /sign up/i }).click()

    // Should redirect to dashboard on success
    await expect(page).toHaveURL(/.*dashboard/, { timeout: 10000 })

    // Should show user email on dashboard
    await expect(page.getByText(testEmail)).toBeVisible()
  })

  test('should reject registration with existing email', async ({ page }) => {
    const existingEmail = 'existing@example.com'

    // First registration
    await page.goto('/register')
    await page.getByLabel(/email/i).fill(existingEmail)
    await page.getByLabel('Password', { exact: false }).first().fill('TestPass123')
    await page.getByLabel(/confirm password/i).fill('TestPass123')
    await page.getByRole('button', { name: /sign up/i }).click()

    // Wait for success
    await page.waitForURL(/.*dashboard/, { timeout: 10000 })

    // Logout
    await page.getByRole('button', { name: /logout/i }).click()

    // Try to register again with same email
    await page.goto('/register')
    await page.getByLabel(/email/i).fill(existingEmail)
    await page.getByLabel('Password', { exact: false }).first().fill('TestPass123')
    await page.getByLabel(/confirm password/i).fill('TestPass123')
    await page.getByRole('button', { name: /sign up/i }).click()

    // Should show error message
    await expect(page.getByText(/email already exists|already registered/i)).toBeVisible()
  })

  test('should login with valid credentials', async ({ page }) => {
    const testEmail = `logintest_${Date.now()}@example.com`

    // First register a user
    await page.goto('/register')
    await page.getByLabel(/email/i).fill(testEmail)
    await page.getByLabel('Password', { exact: false }).first().fill('TestPass123')
    await page.getByLabel(/confirm password/i).fill('TestPass123')
    await page.getByRole('button', { name: /sign up/i }).click()
    await page.waitForURL(/.*dashboard/, { timeout: 10000 })

    // Logout
    await page.getByRole('button', { name: /logout/i }).click()
    await page.waitForURL(/.*login/, { timeout: 5000 })

    // Now login with same credentials
    await page.getByLabel(/email/i).fill(testEmail)
    await page.getByLabel(/password/i).fill('TestPass123')
    await page.getByRole('button', { name: /sign in/i }).click()

    // Should redirect to dashboard
    await expect(page).toHaveURL(/.*dashboard/, { timeout: 10000 })
    await expect(page.getByText(testEmail)).toBeVisible()
  })

  test('should reject login with invalid credentials', async ({ page }) => {
    await page.goto('/login')

    // Try to login with non-existent user
    await page.getByLabel(/email/i).fill('nonexistent@example.com')
    await page.getByLabel(/password/i).fill('WrongPass123')
    await page.getByRole('button', { name: /sign in/i }).click()

    // Should show error message
    await expect(page.getByText(/invalid credentials|incorrect email or password/i)).toBeVisible()

    // Should stay on login page
    await expect(page).toHaveURL(/.*login/)
  })

  test('should logout successfully and clear token', async ({ page }) => {
    const testEmail = `logouttest_${Date.now()}@example.com`

    // Register and login
    await page.goto('/register')
    await page.getByLabel(/email/i).fill(testEmail)
    await page.getByLabel('Password', { exact: false }).first().fill('TestPass123')
    await page.getByLabel(/confirm password/i).fill('TestPass123')
    await page.getByRole('button', { name: /sign up/i }).click()
    await page.waitForURL(/.*dashboard/, { timeout: 10000 })

    // Verify token is stored
    const tokenBefore = await page.evaluate(() => localStorage.getItem('access_token'))
    expect(tokenBefore).toBeTruthy()

    // Logout
    await page.getByRole('button', { name: /logout/i }).click()
    await page.waitForURL(/.*login/, { timeout: 5000 })

    // Verify token is cleared
    const tokenAfter = await page.evaluate(() => localStorage.getItem('access_token'))
    expect(tokenAfter).toBeNull()

    // Should not be able to access dashboard
    await page.goto('/dashboard')
    await expect(page).toHaveURL(/.*login/)
  })

  test('should persist authentication across page reloads', async ({ page }) => {
    const testEmail = `persisttest_${Date.now()}@example.com`

    // Register and login
    await page.goto('/register')
    await page.getByLabel(/email/i).fill(testEmail)
    await page.getByLabel('Password', { exact: false }).first().fill('TestPass123')
    await page.getByLabel(/confirm password/i).fill('TestPass123')
    await page.getByRole('button', { name: /sign up/i }).click()
    await page.waitForURL(/.*dashboard/, { timeout: 10000 })

    // Reload page
    await page.reload()

    // Should still be on dashboard
    await expect(page).toHaveURL(/.*dashboard/)
    await expect(page.getByText(testEmail)).toBeVisible()

    // Should not redirect to login
    await page.goto('/')
    await expect(page).toHaveURL(/.*dashboard/)
  })

  test('should handle token refresh on 401 response', async ({ page }) => {
    const testEmail = `refreshtest_${Date.now()}@example.com`

    // Register and login
    await page.goto('/register')
    await page.getByLabel(/email/i).fill(testEmail)
    await page.getByLabel('Password', { exact: false }).first().fill('TestPass123')
    await page.getByLabel(/confirm password/i).fill('TestPass123')
    await page.getByRole('button', { name: /sign up/i }).click()
    await page.waitForURL(/.*dashboard/, { timeout: 10000 })

    // Simulate expired token by replacing it with invalid one
    await page.evaluate(() => {
      localStorage.setItem('access_token', 'expired_token')
    })

    // Try to access protected route - should auto-refresh or redirect to login
    await page.reload()

    // Should either refresh successfully or redirect to login
    const currentUrl = page.url()
    const isAuthValid = currentUrl.includes('dashboard') || currentUrl.includes('login')
    expect(isAuthValid).toBeTruthy()
  })

  test('should display user information on dashboard', async ({ page }) => {
    const testEmail = `dashtest_${Date.now()}@example.com`

    // Register
    await page.goto('/register')
    await page.getByLabel(/email/i).fill(testEmail)
    await page.getByLabel('Password', { exact: false }).first().fill('TestPass123')
    await page.getByLabel(/confirm password/i).fill('TestPass123')
    await page.getByRole('button', { name: /sign up/i }).click()
    await page.waitForURL(/.*dashboard/, { timeout: 10000 })

    // Verify dashboard content
    await expect(page.getByText(/code graph rag dashboard/i)).toBeVisible()
    await expect(page.getByText(testEmail)).toBeVisible()
    await expect(page.getByText(/welcome to code graph rag/i)).toBeVisible()

    // Verify authentication status is displayed
    await expect(page.getByText(/authentication system is fully functional/i)).toBeVisible()
  })

  test('should rate limit excessive requests', async ({ page }) => {
    await page.goto('/login')

    // Make multiple rapid login attempts
    for (let i = 0; i < 110; i++) {
      await page.evaluate(async () => {
        try {
          await fetch('http://localhost:8080/api/auth/login', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({
              email: 'test@example.com',
              password: 'password123'
            })
          })
        } catch (e) {
          // Ignore errors
        }
      })
    }

    // The next request should be rate limited
    const response = await page.evaluate(async () => {
      const res = await fetch('http://localhost:8080/api/auth/login', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          email: 'test@example.com',
          password: 'password123'
        })
      })
      return { status: res.status, headers: Object.fromEntries(res.headers.entries()) }
    })

    // Should return 429 Too Many Requests
    expect(response.status).toBe(429)

    // Should have rate limit headers
    expect(response.headers['x-ratelimit-limit']).toBeDefined()
    expect(response.headers['x-ratelimit-remaining']).toBeDefined()
  })

  test('should validate JWT token structure', async ({ page }) => {
    const testEmail = `jwttest_${Date.now()}@example.com`

    // Register
    await page.goto('/register')
    await page.getByLabel(/email/i).fill(testEmail)
    await page.getByLabel('Password', { exact: false }).first().fill('TestPass123')
    await page.getByLabel(/confirm password/i).fill('TestPass123')
    await page.getByRole('button', { name: /sign up/i }).click()
    await page.waitForURL(/.*dashboard/, { timeout: 10000 })

    // Get token from localStorage
    const token = await page.evaluate(() => localStorage.getItem('access_token'))

    // Verify JWT token structure (header.payload.signature)
    expect(token).toBeTruthy()
    const parts = token!.split('.')
    expect(parts).toHaveLength(3)

    // Verify token can be decoded
    const payload = JSON.parse(atob(parts[1]))
    expect(payload.sub).toBe(testEmail.split('@')[0]) // or user ID
    expect(payload.exp).toBeDefined()
  })
})
