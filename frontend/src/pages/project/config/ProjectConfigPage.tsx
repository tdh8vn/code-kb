// P7-013: ProjectConfigPage - Project configuration management
import { useState, useEffect } from 'react'
import { useParams, useNavigate, Link } from 'react-router-dom'
import { Layout } from '@/components/layout'
import { Button } from '@/components/ui/Button'
import { Skeleton } from '@/components/ui/Skeleton'
import { SystemOverviewWizard } from '@/components/project-config'
import { useProject } from '@/hooks/useProjects'
import { projectsApi } from '@/services/api/projects'
import { useToast } from '@/components/ui/Toast'
import type { ProjectConfig, UpdateProjectConfigRequest } from '@/types/project'
import { ArrowLeft, Settings, Edit3, CheckCircle } from 'lucide-react'

type ViewMode = 'view' | 'edit'

export function ProjectConfigPage() {
  const { id } = useParams<{ id: string }>()
  const navigate = useNavigate()
  const { toast } = useToast()
  const { data: projectData, isLoading: projectLoading, refetch } = useProject(id!)

  const [config, setConfig] = useState<ProjectConfig | null>(null)
  const [configLoading, setConfigLoading] = useState(true)
  const [viewMode, setViewMode] = useState<ViewMode>('view')
  const [saving, setSaving] = useState(false)

  useEffect(() => {
    if (id) {
      loadConfig()
    }
  }, [id])

  const loadConfig = async () => {
    setConfigLoading(true)
    try {
      const data = await projectsApi.getConfig(id!)
      setConfig(data)
    } catch (e) {
      // Config might not exist yet - that's okay
      console.log('No config found, starting fresh')
      setConfig(null)
    } finally {
      setConfigLoading(false)
    }
  }

  const handleSave = async (data: UpdateProjectConfigRequest) => {
    setSaving(true)
    try {
      const updated = await projectsApi.updateConfig(id!, data)
      setConfig(updated)
      setViewMode('view')
      toast({
        title: 'Configuration saved',
        description: 'Your project configuration has been updated successfully.',
        type: 'success',
      })
      refetch()
    } catch (e) {
      toast({
        title: 'Failed to save',
        description: 'There was an error saving your configuration. Please try again.',
        type: 'error',
      })
      throw e
    } finally {
      setSaving(false)
    }
  }

  if (projectLoading || configLoading) {
    return (
      <Layout>
        <div className="max-w-4xl mx-auto space-y-6">
          <Skeleton className="h-10 w-64" />
          <Skeleton className="h-96 w-full" />
        </div>
      </Layout>
    )
  }

  const project = projectData?.project

  if (!project) {
    return (
      <Layout>
        <div className="max-w-4xl mx-auto text-center py-12">
          <h2 className="text-xl font-medium text-gray-900 dark:text-gray-100">
            Project not found
          </h2>
          <Button variant="outline" onClick={() => navigate('/dashboard')} className="mt-4">
            Back to Dashboard
          </Button>
        </div>
      </Layout>
    )
  }

  const hasConfig = config && (
    config.system_overview ||
    (config.tech_stack && config.tech_stack.length > 0) ||
    (config.business_domains && config.business_domains.length > 0) ||
    (config.critical_components && config.critical_components.length > 0)
  )

  return (
    <Layout>
      <div className="max-w-4xl mx-auto">
        {/* Back link */}
        <Link
          to={`/projects/${id}`}
          className="inline-flex items-center text-sm text-gray-500 hover:text-gray-700 dark:text-gray-400 dark:hover:text-gray-200 mb-4"
        >
          <ArrowLeft className="h-4 w-4 mr-1" />
          Back to Project
        </Link>

        {/* Header */}
        <div className="bg-white dark:bg-gray-800 rounded-lg border border-gray-200 dark:border-gray-700 p-6 mb-6">
          <div className="flex items-start justify-between">
            <div className="flex items-center gap-3">
              <div className="p-2 bg-blue-100 dark:bg-blue-900/30 rounded-lg">
                <Settings className="h-6 w-6 text-blue-600 dark:text-blue-400" />
              </div>
              <div>
                <h1 className="text-xl font-bold text-gray-900 dark:text-gray-100">
                  Project Configuration
                </h1>
                <p className="text-sm text-gray-500 dark:text-gray-400">
                  {project.name}
                </p>
              </div>
            </div>

            {viewMode === 'view' && (
              <Button variant="outline" onClick={() => setViewMode('edit')}>
                <Edit3 className="h-4 w-4 mr-2" />
                {hasConfig ? 'Edit' : 'Configure'}
              </Button>
            )}
          </div>
        </div>

        {/* Content */}
        {viewMode === 'edit' ? (
          <div className="bg-white dark:bg-gray-800 rounded-lg border border-gray-200 dark:border-gray-700 p-6">
            <SystemOverviewWizard
              initialConfig={config}
              onSave={handleSave}
              onCancel={() => setViewMode('view')}
              isLoading={saving}
            />
          </div>
        ) : hasConfig ? (
          <div className="space-y-6">
            {/* System Overview */}
            {config?.system_overview && (
              <ConfigSection title="System Overview">
                <p className="text-gray-600 dark:text-gray-400 whitespace-pre-wrap">
                  {config.system_overview}
                </p>
              </ConfigSection>
            )}

            {/* Tech Stack */}
            {config?.tech_stack && config.tech_stack.length > 0 && (
              <ConfigSection title="Tech Stack">
                <div className="flex flex-wrap gap-2">
                  {config.tech_stack.map((tech) => (
                    <span
                      key={tech}
                      className="px-3 py-1 bg-blue-100 dark:bg-blue-900/30 text-blue-800 dark:text-blue-300 rounded-full text-sm"
                    >
                      {tech}
                    </span>
                  ))}
                </div>
              </ConfigSection>
            )}

            {/* Business Domains */}
            {config?.business_domains && config.business_domains.length > 0 && (
              <ConfigSection title="Business Domains">
                <div className="flex flex-wrap gap-2">
                  {config.business_domains.map((domain) => (
                    <span
                      key={domain}
                      className="px-3 py-1 bg-green-100 dark:bg-green-900/30 text-green-800 dark:text-green-300 rounded-full text-sm"
                    >
                      {domain}
                    </span>
                  ))}
                </div>
              </ConfigSection>
            )}

            {/* Critical Components */}
            {config?.critical_components && config.critical_components.length > 0 && (
              <ConfigSection title="Critical Components">
                <div className="flex flex-wrap gap-2">
                  {config.critical_components.map((component) => (
                    <span
                      key={component}
                      className="px-3 py-1 bg-purple-100 dark:bg-purple-900/30 text-purple-800 dark:text-purple-300 rounded-full text-sm"
                    >
                      {component}
                    </span>
                  ))}
                </div>
              </ConfigSection>
            )}

            {/* Configuration Status */}
            <div className="bg-green-50 dark:bg-green-900/20 border border-green-200 dark:border-green-800 rounded-lg p-4">
              <div className="flex items-center gap-2 text-green-700 dark:text-green-400">
                <CheckCircle className="h-5 w-5" />
                <span className="font-medium">Configuration Complete</span>
              </div>
              <p className="mt-1 text-sm text-green-600 dark:text-green-500">
                Your project is configured and ready for indexing with AI enrichment.
              </p>
            </div>
          </div>
        ) : (
          <div className="bg-white dark:bg-gray-800 rounded-lg border border-gray-200 dark:border-gray-700 p-8 text-center">
            <div className="mx-auto w-16 h-16 bg-gray-100 dark:bg-gray-700 rounded-full flex items-center justify-center mb-4">
              <Settings className="h-8 w-8 text-gray-400" />
            </div>
            <h3 className="text-lg font-medium text-gray-900 dark:text-gray-100 mb-2">
              No Configuration Yet
            </h3>
            <p className="text-gray-500 dark:text-gray-400 mb-6 max-w-md mx-auto">
              Configure your project to help the AI understand your codebase better. This improves
              enrichment quality and query results.
            </p>
            <Button onClick={() => setViewMode('edit')}>
              <Settings className="h-4 w-4 mr-2" />
              Start Configuration
            </Button>
          </div>
        )}
      </div>
    </Layout>
  )
}

// Helper component for config sections
function ConfigSection({ title, children }: { title: string; children: React.ReactNode }) {
  return (
    <div className="bg-white dark:bg-gray-800 rounded-lg border border-gray-200 dark:border-gray-700 p-6">
      <h3 className="text-lg font-medium text-gray-900 dark:text-gray-100 mb-4">
        {title}
      </h3>
      {children}
    </div>
  )
}

export default ProjectConfigPage
