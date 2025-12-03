import { useAuthStore } from '../stores/authStore'
import { useNavigate } from 'react-router-dom'

export function DashboardPage() {
  const { user, logout } = useAuthStore()
  const navigate = useNavigate()

  const handleLogout = async () => {
    await logout()
    navigate('/login')
  }

  return (
    <div className="min-h-screen bg-gray-50">
      {/* Header */}
      <header className="bg-white shadow">
        <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-4 flex justify-between items-center">
          <h1 className="text-2xl font-bold text-gray-900">
            Code Graph RAG Dashboard
          </h1>
          <div className="flex items-center space-x-4">
            <span className="text-sm text-gray-600">{user?.email}</span>
            <button
              onClick={handleLogout}
              className="px-4 py-2 bg-red-600 text-white rounded hover:bg-red-700 transition-colors"
            >
              Logout
            </button>
          </div>
        </div>
      </header>

      {/* Main Content */}
      <main className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-8">
        <div className="bg-white rounded-lg shadow p-6">
          <h2 className="text-xl font-semibold text-gray-900 mb-4">
            Welcome to Code Graph RAG!
          </h2>
          <p className="text-gray-600 mb-4">
            You are successfully logged in as <strong>{user?.email}</strong>
          </p>
          <div className="bg-blue-50 border border-blue-200 rounded-md p-4">
            <p className="text-sm text-blue-800">
              <strong>Status:</strong> Authentication system is fully functional!
            </p>
            <ul className="mt-2 text-sm text-blue-700 list-disc list-inside space-y-1">
              <li>User registration ✓</li>
              <li>Login with JWT authentication ✓</li>
              <li>Protected routes ✓</li>
              <li>Token refresh on 401 ✓</li>
              <li>Logout with token blacklist ✓</li>
            </ul>
          </div>

          <div className="mt-6 p-4 bg-gray-50 rounded-md">
            <h3 className="font-medium text-gray-900 mb-2">Next Steps:</h3>
            <ul className="text-sm text-gray-600 space-y-1">
              <li>• Phase 2: Implement parser & indexing engine</li>
              <li>• Phase 3: Add project management features</li>
              <li>• Phase 4: Integrate embedding & vector search</li>
              <li>• Phase 5: Add LLM integration & enrichment</li>
            </ul>
          </div>
        </div>
      </main>
    </div>
  )
}
