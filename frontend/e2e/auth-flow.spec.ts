import { test, expect } from '@playwright/test'

test.describe('Authentication Flow', () => {
  test.beforeEach(async ({ page }) => {
    // Clear localStorage before each test
    await page.goto('/')
    await page.evaluate(() => localStorage.clear())
  })

  test('should redirect unauthenticated users to login page', async ({ page }) => {
    await page.goto('/')
    await expect(page).toHaveURL(/.*login/)
  })

  test('should redirect to login when accessing protected routes', async ({ page }) => {
    await page.goto('/dashboard')
    await expect(page).toHaveURL(/.*login/)
  })

  test('should display login form with required fields', async ({ page }) => {
    await page.goto('/login')

    // Check form elements exist
    await expect(page.getByLabel(/email/i)).toBeVisible()
    await expect(page.getByLabel(/password/i)).toBeVisible()
    await expect(page.getByRole('button', { name: /sign in/i })).toBeVisible()

    // Check link to register
    await expect(page.getByText(/don't have an account/i)).toBeVisible()
  })

  test('should display register form with all required fields', async ({ page }) => {
    await page.goto('/register')

    // Check form elements exist
    await expect(page.getByLabel(/email/i)).toBeVisible()
    await expect(page.getByLabel('Password', { exact: true })).toBeVisible()
    await expect(page.getByLabel(/confirm password/i)).toBeVisible()
    await expect(page.getByRole('button', { name: /sign up/i })).toBeVisible()

    // Check link to login
    await expect(page.getByText(/already have an account/i)).toBeVisible()
  })

  test('should navigate between login and register pages', async ({ page }) => {
    await page.goto('/login')

    // Click on register link
    await page.getByText(/sign up/i).first().click()
    await expect(page).toHaveURL(/.*register/)

    // Click on login link
    await page.getByText(/sign in/i).first().click()
    await expect(page).toHaveURL(/.*login/)
  })

  test('should show validation errors for empty login form', async ({ page }) => {
    await page.goto('/login')

    // Try to submit empty form
    await page.getByRole('button', { name: /sign in/i }).click()

    // Check for validation errors
    await expect(page.getByText(/email is required/i)).toBeVisible()
    await expect(page.getByText(/password must be at least/i)).toBeVisible()
  })

  test('should validate email format on login form', async ({ page }) => {
    await page.goto('/login')

    // Enter invalid email
    await page.getByLabel(/email/i).fill('invalid-email')
    await page.getByLabel(/password/i).fill('password123')
    
    // Blur the field to trigger validation, then click submit
    await page.getByLabel(/password/i).blur()
    await page.getByRole('button', { name: /sign in/i }).click()

    // Wait a bit for validation to complete
    await page.waitForTimeout(500)

    // Check for email validation error - zod should show "Invalid email format"
    await expect(page.getByText(/invalid email/i)).toBeVisible({ timeout: 5000 })
  })

  test('should validate password length on login form', async ({ page }) => {
    await page.goto('/login')

    // Enter short password
    await page.getByLabel(/email/i).fill('test@example.com')
    await page.getByLabel(/password/i).fill('short')
    await page.getByRole('button', { name: /sign in/i }).click()

    // Check for password validation error
    await expect(page.getByText(/password must be at least 8 characters/i)).toBeVisible()
  })

  test('should show validation errors for empty register form', async ({ page }) => {
    await page.goto('/register')

    // Try to submit empty form
    await page.getByRole('button', { name: /sign up/i }).click()

    // Check for validation errors
    await expect(page.getByText(/email is required/i)).toBeVisible()
  })

  test('should validate password requirements on register form', async ({ page }) => {
    await page.goto('/register')

    await page.getByLabel(/email/i).fill('test@example.com')

    // Test password without uppercase
    await page.getByLabel('Password', { exact: false }).first().fill('lowercase123')
    await page.getByRole('button', { name: /sign up/i }).click()
    await expect(page.getByText(/must contain uppercase letter/i)).toBeVisible()

    // Test password without lowercase
    await page.getByLabel('Password', { exact: false }).first().fill('UPPERCASE123')
    await page.getByRole('button', { name: /sign up/i }).click()
    await expect(page.getByText(/must contain lowercase letter/i)).toBeVisible()

    // Test password without number
    await page.getByLabel('Password', { exact: false }).first().fill('NoNumbers')
    await page.getByRole('button', { name: /sign up/i }).click()
    await expect(page.getByText(/must contain number/i)).toBeVisible()
  })

  test('should validate password confirmation on register form', async ({ page }) => {
    await page.goto('/register')

    await page.getByLabel(/email/i).fill('test@example.com')
    await page.getByLabel('Password', { exact: false }).first().fill('ValidPass123')
    await page.getByLabel(/confirm password/i).fill('DifferentPass123')

    await page.getByRole('button', { name: /sign up/i }).click()

    // Check for password mismatch error
    await expect(page.getByText(/passwords don't match/i)).toBeVisible()
  })

  test('should accept valid registration form inputs', async ({ page }) => {
    await page.goto('/register')

    // Fill valid registration data
    await page.getByLabel(/email/i).fill('newuser@example.com')
    await page.getByLabel('Password', { exact: false }).first().fill('ValidPass123')
    await page.getByLabel(/confirm password/i).fill('ValidPass123')

    // Form should be submittable (button should be enabled)
    const submitButton = page.getByRole('button', { name: /sign up/i })
    await expect(submitButton).toBeEnabled()
  })

  test('should accept valid login form inputs', async ({ page }) => {
    await page.goto('/login')

    // Fill valid login data
    await page.getByLabel(/email/i).fill('user@example.com')
    await page.getByLabel(/password/i).fill('ValidPass123')

    // Form should be submittable (button should be enabled)
    const submitButton = page.getByRole('button', { name: /sign in/i })
    await expect(submitButton).toBeEnabled()
  })

  test('should handle network errors gracefully', async ({ page }) => {
    // Intercept API calls and simulate network error
    await page.route('**/api/auth/**', route => {
      route.abort('failed')
    })

    await page.goto('/login')

    await page.getByLabel(/email/i).fill('user@example.com')
    await page.getByLabel(/password/i).fill('ValidPass123')
    await page.getByRole('button', { name: /sign in/i }).click()

    // Should show error message
    await expect(page.getByText(/error/i)).toBeVisible()
  })

  test('should show loading state during form submission', async ({ page }) => {
    // Intercept API calls and delay response
    await page.route('**/api/auth/login', async route => {
      await new Promise(resolve => setTimeout(resolve, 1000))
      await route.fulfill({
        status: 200,
        body: JSON.stringify({
          user: { id: '1', email: 'user@example.com' },
          token: 'fake-token'
        })
      })
    })

    await page.goto('/login')

    await page.getByLabel(/email/i).fill('user@example.com')
    await page.getByLabel(/password/i).fill('ValidPass123')

    // Click submit and check for loading state
    await page.getByRole('button', { name: /sign in/i }).click()

    // Button should show loading state or be disabled
    const submitButton = page.getByRole('button', { name: /signing in/i })
    await expect(submitButton).toBeDisabled()
  })
})
