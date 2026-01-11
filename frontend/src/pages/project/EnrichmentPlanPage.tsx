import { useState, useCallback, useMemo, useRef, useEffect } from 'react'
import { useParams, Link, useNavigate } from 'react-router-dom'
import { Layout } from '@/components/layout'
import { useProject, useStartEnrichment } from '@/hooks/useProjects'
import { useEnrichmentPlan } from '@/hooks/useEnrichmentPlan'
import { EnrichmentConfigPanel, EnrichmentPreviewPanel, HighlightState } from '@/components/enrichment-config'
import type { EnrichmentEntityType } from '@/types/enrichment'
import { Skeleton } from '@/components/ui'
import { ArrowLeft, AlertCircle, Settings, Sparkles, CheckCircle } from 'lucide-react'

export function EnrichmentPlanPage() {
  const { id } = useParams<{ id: string }>()
  const navigate = useNavigate()
  const { data: projectData, isLoading: projectLoading } = useProject(id!)
  const { data: enrichmentPlan, isLoading: planLoading, error: planError, refetch: refetchPlan } = useEnrichmentPlan(
    id!,
    projectData?.project?.status === 'indexed' || projectData?.project?.status === 'enriched'
  )
  const startEnrichment = useStartEnrichment()

  // Highlight state for real-time preview
  const [highlightState, setHighlightState] = useState<HighlightState>({
    templateId: null,
    ruleId: null,
    classification: null,
  })

  // Debounce timer ref for hover events
  const debounceTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null)

  // Cleanup debounce timer on unmount
  useEffect(() => {
    return () => {
      if (debounceTimerRef.current) {
        clearTimeout(debounceTimerRef.current)
      }
    }
  }, [])

  // Debounced highlight handler (100ms delay)
  const handleHighlight = useCallback((state: HighlightState) => {
    // Clear previous timer
    if (debounceTimerRef.current) {
      clearTimeout(debounceTimerRef.current)
    }

    // Set new timer
    debounceTimerRef.current = setTimeout(() => {
      setHighlightState(state)
    }, 100)
  }, [])

  // Callback for data changes (templates/rules/classifications)
  const handleDataChange = useCallback(() => {
    refetchPlan()
  }, [refetchPlan])

  // Handle Start Enrichment button
  const handleStartEnrichment = async () => {
    try {
      await startEnrichment.mutateAsync({ id: id! })
      navigate(`/projects/${id}/indexing`)
    } catch (error) {
      console.error('Failed to start enrichment:', error)
    }
  }

  // Count templates and rules for flow diagram
  const { classificationTemplateCount, enrichmentTemplateCount, ruleCount } = useMemo(() => {
    // TODO: Fetch actual counts from API
    // For now, return placeholder values
    return {
      classificationTemplateCount: 0,
      enrichmentTemplateCount: enrichmentPlan?.entity_types.reduce((acc: number, et: EnrichmentEntityType) => {
        return acc + (et.active_templates?.length || (et.active_template ? 1 : 0))
      }, 0) || 0,
      ruleCount: 0,
    }
  }, [enrichmentPlan])

  // Loading state
  if (projectLoading || planLoading) {
    return (
      <Layout>
        <div className="max-w-7xl mx-auto space-y-6">
          <Skeleton className="h-8 w-48" />
          <div className="flex gap-6">
            <Skeleton className="w-2/5 h-[600px]" />
            <Skeleton className="flex-1 h-[600px]" />
          </div>
        </div>
      </Layout>
    )
  }

  // Project not found
  if (!projectData?.project) {
    return (
      <Layout>
        <div className="max-w-7xl mx-auto">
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
        <div className="max-w-7xl mx-auto">
          <Link
            to={`/projects/${id}`}
            className="inline-flex items-center text-sm text-gray-500 hover:text-gray-700 dark:text-gray-400 dark:hover:text-gray-300 mb-4"
          >
            <ArrowLeft className="h-4 w-4 mr-1" />
            Back to Project
          </Link>

          <div className="bg-yellow-50 dark:bg-yellow-900/20 border border-yellow-200 dark:border-yellow-800 rounded-lg p-6 text-center">
            <Settings className="h-10 w-10 text-yellow-500 dark:text-yellow-400 mx-auto mb-3" />
            <h3 className="text-lg font-medium text-yellow-800 dark:text-yellow-200">Project must be indexed first</h3>
            <p className="mt-2 text-sm text-yellow-700 dark:text-yellow-300">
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
      <div className="max-w-7xl mx-auto">
        {/* Back button */}
        <Link
          to={`/projects/${id}`}
          className="inline-flex items-center text-sm text-gray-500 hover:text-gray-700 dark:text-gray-400 dark:hover:text-gray-300 mb-4"
        >
          <ArrowLeft className="h-4 w-4 mr-1" />
          Back to Project
        </Link>

        {/* Header */}
        <div className="mb-6">
          <div className="flex items-center justify-between">
            <div>
              <h1 className="text-2xl font-bold text-gray-900 dark:text-gray-100 flex items-center gap-2">
                <Sparkles className="h-6 w-6" />
                Enrichment Configuration
              </h1>
              <p className="mt-1 text-gray-600 dark:text-gray-400">
                Configure classification and enrichment for <strong>{project.name}</strong>
              </p>
            </div>
            {isEnriched && (
              <div className="flex items-center gap-2 px-3 py-1.5 bg-green-50 dark:bg-green-900/20 border border-green-200 dark:border-green-800 rounded-lg">
                <CheckCircle className="h-4 w-4 text-green-600 dark:text-green-400" />
                <span className="text-sm text-green-700 dark:text-green-300 font-medium">Enriched</span>
              </div>
            )}
          </div>
        </div>

        {/* Error state */}
        {planError && (
          <div className="bg-red-50 dark:bg-red-900/20 border border-red-200 dark:border-red-800 rounded-lg p-4 mb-6">
            <div className="flex items-start gap-2">
              <AlertCircle className="h-5 w-5 text-red-500 dark:text-red-400 flex-shrink-0 mt-0.5" />
              <div>
                <h4 className="font-medium text-red-800 dark:text-red-200">Failed to load enrichment plan</h4>
                <p className="text-sm text-red-700 dark:text-red-300 mt-1">
                  {planError instanceof Error ? planError.message : 'An error occurred'}
                </p>
              </div>
            </div>
          </div>
        )}

        {/* 2-Column Layout */}
        <div className="flex gap-6 h-[calc(100vh-240px)] min-h-[600px]">
          {/* Left: Config Panel (40%) */}
          <div className="w-2/5 flex-shrink-0" role="complementary" aria-label="Configuration panel">
            <EnrichmentConfigPanel
              projectId={id!}
              onHighlight={handleHighlight}
              onDataChange={handleDataChange}
              classificationTemplateCount={classificationTemplateCount}
              enrichmentTemplateCount={enrichmentTemplateCount}
              ruleCount={ruleCount}
            />
          </div>

          {/* Right: Preview Panel (60%) */}
          <div className="flex-1 min-w-0" role="main" aria-label="Preview panel">
            <EnrichmentPreviewPanel
              projectId={id!}
              plan={enrichmentPlan}
              highlightState={highlightState}
              onStartEnrichment={handleStartEnrichment}
              isStartingEnrichment={startEnrichment.isPending}
            />
          </div>
        </div>

        {/* Help section */}
        <div className="mt-6 bg-gray-50 dark:bg-gray-900 rounded-lg p-4 border border-gray-200 dark:border-gray-700">
          <h4 className="text-sm font-medium text-gray-700 dark:text-gray-300 mb-2">Two-Step Enrichment</h4>
          <div className="grid grid-cols-2 gap-4 text-sm text-gray-600 dark:text-gray-400">
            <div>
              <h5 className="font-medium text-gray-700 dark:text-gray-300 mb-1">Step 1: Classification</h5>
              <ul className="space-y-1">
                <li>• Categorize nodes (Class → Controller/Repository/Service/Entity)</li>
                <li>• Use pattern matching and LLM-based classification</li>
                <li>• Classification results guide Step 2 template selection</li>
              </ul>
            </div>
            <div>
              <h5 className="font-medium text-gray-700 dark:text-gray-300 mb-1">Step 2: Deep Enrichment</h5>
              <ul className="space-y-1">
                <li>• Extract detailed information using LLM templates</li>
                <li>• Apply different templates based on classification</li>
                <li>• Rules control template selection (path patterns, classifications)</li>
              </ul>
            </div>
          </div>
          <div className="mt-3 pt-3 border-t border-gray-200 dark:border-gray-700">
            <p className="text-sm text-gray-600 dark:text-gray-400">
              <strong>Tip:</strong> Hover over templates or rules in the left panel to highlight matching entities in the preview.
              Configure classification templates first, then set up enrichment templates and rules.
            </p>
          </div>
        </div>
      </div>
    </Layout>
  )
}
