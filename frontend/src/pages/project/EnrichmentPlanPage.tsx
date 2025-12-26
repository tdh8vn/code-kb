import { useParams, Link, useNavigate } from 'react-router-dom'
import { Layout } from '@/components/layout'
import { useProject, useStartEnrichment } from '@/hooks/useProjects'
import { useEnrichmentPlan } from '@/hooks/useEnrichmentPlan'
import { EnrichmentPlanViewer, SelectiveEnrichmentPanel } from '@/components/enrichment'
import { Skeleton } from '@/components/ui'
import { ArrowLeft, AlertCircle, Settings, Sparkles, CheckCircle } from 'lucide-react'

export function EnrichmentPlanPage() {
  const { id } = useParams<{ id: string }>()
  const navigate = useNavigate()
  const { data: projectData, isLoading: projectLoading } = useProject(id!)
  const { data: enrichmentPlan, isLoading: planLoading, error: planError } = useEnrichmentPlan(
    id!,
    projectData?.project?.status === 'indexed' || projectData?.project?.status === 'enriched'
  )
  const startEnrichment = useStartEnrichment()

  const handleStartEnrichment = async () => {
    try {
      await startEnrichment.mutateAsync({ id: id! })
      // Navigate to indexing progress page to see enrichment progress
      navigate(`/projects/${id}/indexing`)
    } catch (error) {
      console.error('Failed to start enrichment:', error)
    }
  }

  const handleConfigureTemplate = (entityType: string) => {
    navigate(`/projects/${id}/enrichment-templates?type=${entityType.toLowerCase()}`)
  }

  const handleManageRules = () => {
    navigate(`/projects/${id}/enrichment-rules`)
  }

  const handleManageTemplates = () => {
    navigate(`/projects/${id}/enrichment-templates`)
  }

  if (projectLoading || planLoading) {
    return (
      <Layout>
        <div className="max-w-6xl mx-auto space-y-6">
          <Skeleton className="h-8 w-48" />
          <Skeleton className="h-32 w-full" />
          <Skeleton className="h-96 w-full" />
        </div>
      </Layout>
    )
  }

  if (!projectData?.project) {
    return (
      <Layout>
        <div className="max-w-6xl mx-auto">
          <div className="bg-red-50 border border-red-200 rounded-lg p-6 text-center">
            <AlertCircle className="h-10 w-10 text-red-500 mx-auto mb-3" />
            <h3 className="text-lg font-medium text-red-800">Project not found</h3>
          </div>
        </div>
      </Layout>
    )
  }

  const { project } = projectData

  // Check if project needs to be indexed first
  const isIndexed = project.status === 'indexed'
  const isEnriched = project.status === 'enriched'
  const canViewEnrichment = isIndexed || isEnriched

  if (!canViewEnrichment) {
    return (
      <Layout>
        <div className="max-w-6xl mx-auto">
          <Link
            to={`/projects/${id}`}
            className="inline-flex items-center text-sm text-gray-500 hover:text-gray-700 mb-4"
          >
            <ArrowLeft className="h-4 w-4 mr-1" />
            Back to Project
          </Link>

          <div className="bg-yellow-50 border border-yellow-200 rounded-lg p-6 text-center">
            <Settings className="h-10 w-10 text-yellow-500 mx-auto mb-3" />
            <h3 className="text-lg font-medium text-yellow-800">Project must be indexed first</h3>
            <p className="mt-2 text-sm text-yellow-700">
              Complete the indexing process before configuring enrichment.
            </p>
            <Link
              to={`/projects/${id}/index-plan`}
              className="mt-4 inline-flex items-center px-4 py-2 border border-transparent text-sm font-medium rounded-md text-white bg-blue-600 hover:bg-blue-700"
            >
              View Index Plan
            </Link>
          </div>
        </div>
      </Layout>
    )
  }

  return (
    <Layout>
      <div className="max-w-6xl mx-auto">
        {/* Back button */}
        <Link
          to={`/projects/${id}`}
          className="inline-flex items-center text-sm text-gray-500 hover:text-gray-700 mb-4"
        >
          <ArrowLeft className="h-4 w-4 mr-1" />
          Back to Project
        </Link>

        {/* Header */}
        <div className="mb-6">
          <div className="flex items-center justify-between">
            <div>
              <h1 className="text-2xl font-bold text-gray-900 flex items-center gap-2">
                <Sparkles className="h-6 w-6" />
                {isEnriched ? 'Enrichment Management' : 'Enrichment Plan'}
              </h1>
              <p className="mt-1 text-gray-500">
                {isEnriched
                  ? <>Manage enrichment for <strong>{project.name}</strong>. Run individual templates or rules to update data.</>
                  : <>Configure and preview how code entities will be enriched in <strong>{project.name}</strong></>
                }
              </p>
            </div>
            {isEnriched && (
              <div className="flex items-center gap-2 px-3 py-1.5 bg-green-50 border border-green-200 rounded-lg">
                <CheckCircle className="h-4 w-4 text-green-600" />
                <span className="text-sm text-green-700 font-medium">Enriched</span>
              </div>
            )}
          </div>
        </div>

        {/* Selective Enrichment Panel - shown only for enriched projects */}
        {isEnriched && (
          <div className="mb-6">
            <SelectiveEnrichmentPanel
              projectId={id!}
              projectStatus={project.status}
            />
          </div>
        )}

        {/* Error state */}
        {planError && (
          <div className="bg-red-50 border border-red-200 rounded-lg p-4 mb-6">
            <div className="flex items-start gap-2">
              <AlertCircle className="h-5 w-5 text-red-500 flex-shrink-0 mt-0.5" />
              <div>
                <h4 className="font-medium text-red-800">Failed to load enrichment plan</h4>
                <p className="text-sm text-red-700 mt-1">
                  {planError instanceof Error ? planError.message : 'An error occurred'}
                </p>
              </div>
            </div>
          </div>
        )}

        {/* Enrichment plan viewer */}
        {enrichmentPlan && (
          <EnrichmentPlanViewer
            plan={enrichmentPlan}
            projectId={id}
            onStartEnrichment={
              // Only show Start Enrichment button for indexed (not enriched) projects
              isIndexed && enrichmentPlan.enrichment_enabled ? handleStartEnrichment : undefined
            }
            onConfigureTemplate={handleConfigureTemplate}
            onManageRules={handleManageRules}
            onManageTemplates={handleManageTemplates}
            isStartingEnrichment={startEnrichment.isPending}
          />
        )}

        {/* Help section */}
        <div className="mt-6 bg-gray-50 rounded-lg p-4">
          <h4 className="text-sm font-medium text-gray-700 mb-2">Understanding Enrichment Plans</h4>
          <div className="grid grid-cols-2 gap-4 text-sm text-gray-600">
            <div>
              <h5 className="font-medium text-gray-700 mb-1">Entity Types View</h5>
              <ul className="space-y-1">
                <li>• Shows enrichment configuration by Classes, Methods, Modules</li>
                <li>• Displays template assignments and rule conflicts</li>
                <li>• Best for understanding overall enrichment strategy</li>
              </ul>
            </div>
            <div>
              <h5 className="font-medium text-gray-700 mb-1">File Tree View</h5>
              <ul className="space-y-1">
                <li>• Shows which files contain enrichable entities</li>
                <li>• Displays template resolution per entity</li>
                <li>• Best for identifying specific files that need attention</li>
              </ul>
            </div>
          </div>
          <div className="mt-3 pt-3 border-t border-gray-200">
            <p className="text-sm text-gray-600">
              <strong>Note:</strong> Multiple templates can be applied per entity type. Templates are processed by priority order (higher number = higher priority).
              Templates with match conditions (name patterns, markers, path patterns) allow different enrichment for different classes (e.g., Controllers vs Repositories).
            </p>
          </div>
        </div>
      </div>
    </Layout>
  )
}