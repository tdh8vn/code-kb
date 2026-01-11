import { useEffect, Suspense, lazy } from 'react'
import { BrowserRouter, Routes, Route, Navigate } from 'react-router-dom'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { useAuthStore } from './stores/authStore'
import { ProtectedRoute } from './components/auth'
import { ToastContextProvider } from './components/ui/Toast'
import { LoginPage, RegisterPage } from './pages'

// Lazy load pages for better performance
const DashboardPage = lazy(() => import('./pages/DashboardPage').then(m => ({ default: m.DashboardPage })))
const ProjectDetailPage = lazy(() => import('./pages/project/ProjectDetailPage').then(m => ({ default: m.ProjectDetailPage })))
const ProjectUploadPage = lazy(() => import('./pages/project/ProjectUploadPage').then(m => ({ default: m.ProjectUploadPage })))
const IndexingProgressPage = lazy(() => import('./pages/project/IndexingProgressPage').then(m => ({ default: m.IndexingProgressPage })))
const GraphPage = lazy(() => import('./pages/project/GraphPage').then(m => ({ default: m.GraphPage })))
const GraphBrowserPage = lazy(() => import('./pages/project/GraphBrowserPage').then(m => ({ default: m.GraphBrowserPage })))
const EnrichmentTemplatesPage = lazy(() => import('./pages/project/enrichment-templates/EnrichmentTemplatesPage').then(m => ({ default: m.EnrichmentTemplatesPage })))
const FeaturesPage = lazy(() => import('./pages/project/features/FeaturesPage').then(m => ({ default: m.FeaturesPage })))
const SystemPromptPage = lazy(() => import('./pages/project/system-prompt/SystemPromptPage').then(m => ({ default: m.SystemPromptPage })))
const IndexPlanPage = lazy(() => import('./pages/project/IndexPlanPage').then(m => ({ default: m.IndexPlanPage })))
const EnrichmentPlanPage = lazy(() => import('./pages/project/EnrichmentPlanPage').then(m => ({ default: m.EnrichmentPlanPage })))
const PostIndexConfigPage = lazy(() => import('./pages/project/PostIndexConfigPage').then(m => ({ default: m.PostIndexConfigPage })))
const EnrichmentRulesPage = lazy(() => import('./pages/project/enrichment-rules/EnrichmentRulesPage').then(m => ({ default: m.EnrichmentRulesPage })))
const DynamicNodeTypesPage = lazy(() => import('./pages/project/dynamic-node-types/DynamicNodeTypesPage').then(m => ({ default: m.DynamicNodeTypesPage })))
const ProcessingWorkflowPage = lazy(() => import('./pages/project/ProcessingWorkflowPage').then(m => ({ default: m.ProcessingWorkflowPage })))
const ClassificationTemplatesPage = lazy(() => import('./pages/project/classification-templates/ClassificationTemplatesPage').then(m => ({ default: m.ClassificationTemplatesPage })))
const EmbeddingPage = lazy(() => import('./pages/project/EmbeddingPage').then(m => ({ default: m.EmbeddingPage })))
const McpSettingsPage = lazy(() => import('./pages/project/mcp/McpSettingsPage').then(m => ({ default: m.McpSettingsPage })))
const ParsingRulesPage = lazy(() => import('./pages/project/ParsingRulesPage').then(m => ({ default: m.ParsingRulesPage })))

const queryClient = new QueryClient({
  defaultOptions: {
    queries: {
      refetchOnWindowFocus: false,
      retry: 1,
      staleTime: 5 * 60 * 1000, // 5 minutes
    },
  },
})

function PageLoader() {
  return (
    <div className="min-h-screen bg-gray-100 flex items-center justify-center">
      <div className="animate-spin rounded-full h-8 w-8 border-b-2 border-blue-600" />
    </div>
  )
}

function App() {
  const { loadUserFromStorage, isAuthenticated, isInitialized } = useAuthStore()

  // Load user from localStorage on app start
  useEffect(() => {
    loadUserFromStorage()
  }, [loadUserFromStorage])

  return (
    <QueryClientProvider client={queryClient}>
      <ToastContextProvider>
        <BrowserRouter>
          <Suspense fallback={<PageLoader />}>
            <Routes>
              {/* Public Routes */}
              <Route
                path="/"
                element={
                  !isInitialized ? (
                    <PageLoader />
                  ) : isAuthenticated ? (
                    <Navigate to="/dashboard" replace />
                  ) : (
                    <Navigate to="/login" replace />
                  )
                }
              />
              <Route path="/login" element={<LoginPage />} />
              <Route path="/register" element={<RegisterPage />} />

              {/* Protected Routes */}
              <Route
                path="/dashboard"
                element={
                  <ProtectedRoute>
                    <DashboardPage />
                  </ProtectedRoute>
                }
              />

              {/* Project Routes */}
              <Route
                path="/projects/:id"
                element={
                  <ProtectedRoute>
                    <ProjectDetailPage />
                  </ProtectedRoute>
                }
              />
              <Route
                path="/projects/:id/upload"
                element={
                  <ProtectedRoute>
                    <ProjectUploadPage />
                  </ProtectedRoute>
                }
              />
              <Route
                path="/projects/:id/parsing-rules"
                element={
                  <ProtectedRoute>
                    <ParsingRulesPage />
                  </ProtectedRoute>
                }
              />
              <Route
                path="/projects/:id/index-plan"
                element={
                  <ProtectedRoute>
                    <IndexPlanPage />
                  </ProtectedRoute>
                }
              />
              <Route
                path="/projects/:id/enrichment-plan"
                element={
                  <ProtectedRoute>
                    <EnrichmentPlanPage />
                  </ProtectedRoute>
                }
              />
              <Route
                path="/projects/:id/indexing"
                element={
                  <ProtectedRoute>
                    <IndexingProgressPage />
                  </ProtectedRoute>
                }
              />
              <Route
                path="/projects/:id/graph"
                element={
                  <ProtectedRoute>
                    <GraphPage />
                  </ProtectedRoute>
                }
              />
              <Route
                path="/projects/:id/graph-browser"
                element={
                  <ProtectedRoute>
                    <GraphBrowserPage />
                  </ProtectedRoute>
                }
              />
              <Route
                path="/projects/:id/enrichment-templates"
                element={
                  <ProtectedRoute>
                    <EnrichmentTemplatesPage />
                  </ProtectedRoute>
                }
              />
              <Route
                path="/projects/:id/features"
                element={
                  <ProtectedRoute>
                    <FeaturesPage />
                  </ProtectedRoute>
                }
              />
              <Route
                path="/projects/:id/system-prompt"
                element={
                  <ProtectedRoute>
                    <SystemPromptPage />
                  </ProtectedRoute>
                }
              />
              {/* /config redirects to /post-index-config (Agent Config) */}
              <Route
                path="/projects/:id/config"
                element={<Navigate to="../post-index-config" replace />}
              />
              <Route
                path="/projects/:id/post-index-config"
                element={
                  <ProtectedRoute>
                    <PostIndexConfigPage />
                  </ProtectedRoute>
                }
              />
              <Route
                path="/projects/:id/enrichment-rules"
                element={
                  <ProtectedRoute>
                    <EnrichmentRulesPage />
                  </ProtectedRoute>
                }
              />
              <Route
                path="/projects/:id/dynamic-node-types"
                element={
                  <ProtectedRoute>
                    <DynamicNodeTypesPage />
                  </ProtectedRoute>
                }
              />
              <Route
                path="/projects/:id/workflow"
                element={
                  <ProtectedRoute>
                    <ProcessingWorkflowPage />
                  </ProtectedRoute>
                }
              />
              <Route
                path="/projects/:id/classification-templates"
                element={
                  <ProtectedRoute>
                    <ClassificationTemplatesPage />
                  </ProtectedRoute>
                }
              />
              <Route
                path="/projects/:id/embedding"
                element={
                  <ProtectedRoute>
                    <EmbeddingPage />
                  </ProtectedRoute>
                }
              />
              <Route
                path="/projects/:id/mcp"
                element={
                  <ProtectedRoute>
                    <McpSettingsPage />
                  </ProtectedRoute>
                }
              />

              {/* Catch-all redirect */}
              <Route path="*" element={<Navigate to="/" replace />} />
            </Routes>
          </Suspense>
        </BrowserRouter>
      </ToastContextProvider>
    </QueryClientProvider>
  )
}

export default App
