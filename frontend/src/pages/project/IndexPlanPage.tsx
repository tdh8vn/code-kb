// Index Plan Page - 2-column layout for parser configuration and file preview
// Left: Parser Config Panel (Custom Rules + Dynamic Nodes tabs)
// Right: File Tree Preview with Coverage Stats

import { useState, useCallback, useMemo } from 'react'
import { useParams, Link, useNavigate } from 'react-router-dom'
import { useQueryClient } from '@tanstack/react-query'
import { minimatch } from 'minimatch'
import { Layout } from '@/components/layout'
import { useProject, useIndexPlan, useStartIndexing } from '@/hooks/useProjects'
import { useProjectRules } from '@/hooks/useProjectRules'
import { useDynamicNodeTypes } from '@/hooks/useDynamicNodeTypes'
import { ParserConfigPanel, FileTreePreview } from '@/components/indexing'
import { QuickRuleModal } from '@/components/rules'
import { Skeleton, Button } from '@/components/ui'
import { ArrowLeft, AlertCircle, FileSearch, Play, RotateCcw } from 'lucide-react'
import { inferLanguageFromPattern } from '@/types/project-rule'
import type { FileTreeNode } from '@/types/project'

// Count files matching highlight patterns
function countMatchingFiles(node: FileTreeNode, patterns: string[]): number {
  let count = 0

  if (node.type === 'file') {
    const normalizedPath = node.path.replace(/\\/g, '/')
    const matches = patterns.some(pattern =>
      minimatch(normalizedPath, pattern, { matchBase: true })
    )
    if (matches) count++
  }

  if (node.children) {
    for (const child of node.children) {
      count += countMatchingFiles(child, patterns)
    }
  }

  return count
}

export function IndexPlanPage() {
  const { id } = useParams<{ id: string }>()
  const navigate = useNavigate()
  const queryClient = useQueryClient()

  // Fetch project data
  const { data: projectData, isLoading: projectLoading } = useProject(id!)

  // Enable index plan fetch for projects that have source uploaded
  const projectStatus = projectData?.project?.status
  const canFetchIndexPlan = projectStatus === 'uploaded' ||
    projectStatus === 'indexed' ||
    projectStatus === 'indexing' ||
    projectStatus === 'configured' ||
    projectStatus === 'enriching' ||
    projectStatus === 'enriched'

  const { data: indexPlan, isLoading: planLoading, error: planError, refetch: refetchPlan } = useIndexPlan(
    id!,
    canFetchIndexPlan
  )
  const startIndexing = useStartIndexing()

  // Fetch project rules and dynamic node types
  const { data: rulesData } = useProjectRules(id!)
  const { data: dynamicNodeTypesData } = useDynamicNodeTypes(id!)
  const projectRules = rulesData || []
  const dynamicNodeTypes = dynamicNodeTypesData || []

  // Highlight state for real-time preview
  const [highlightPatterns, setHighlightPatterns] = useState<string[] | null>(null)
  const [highlightType, setHighlightType] = useState<'custom' | 'dynamic' | null>(null)

  // Calculate number of files matching highlight patterns
  const highlightMatchCount = useMemo(() => {
    if (!highlightPatterns || highlightPatterns.length === 0 || !indexPlan?.root) {
      return undefined
    }
    return countMatchingFiles(indexPlan.root, highlightPatterns)
  }, [highlightPatterns, indexPlan?.root])

  // Modal state for quick rule creation
  const [isModalOpen, setIsModalOpen] = useState(false)
  const [modalInitialPattern, setModalInitialPattern] = useState('')
  const [modalInitialLanguage, setModalInitialLanguage] = useState<string | undefined>()

  const handleStartIndexing = async (options?: { incremental?: boolean }) => {
    try {
      await startIndexing.mutateAsync({
        id: id!,
        options: options ? { incremental: options.incremental } : undefined
      })
      // Navigate to indexing progress page after starting
      navigate(`/projects/${id}/indexing`)
    } catch (error) {
      console.error('Failed to start indexing:', error)
    }
  }

  // Handle rule hover for highlighting
  const handleRuleHover = useCallback((patterns: string[] | null, type: 'custom' | 'dynamic' | null) => {
    setHighlightPatterns(patterns)
    setHighlightType(type)
  }, [])

  // Handle rules change - refetch index plan
  const handleRulesChange = useCallback(() => {
    refetchPlan()
    queryClient.invalidateQueries({ queryKey: ['index-plan', id] })
  }, [refetchPlan, queryClient, id])

  // Handle adding a rule from the file tree
  const handleAddRule = useCallback((_filePath: string, pattern: string, language?: string) => {
    setModalInitialPattern(pattern)
    setModalInitialLanguage(language || inferLanguageFromPattern(pattern) || undefined)
    setIsModalOpen(true)
  }, [])

  // Handle rule creation success
  const handleRuleCreated = useCallback(() => {
    handleRulesChange()
  }, [handleRulesChange])

  const handleCloseModal = useCallback(() => {
    setIsModalOpen(false)
    setModalInitialPattern('')
    setModalInitialLanguage(undefined)
  }, [])

  if (projectLoading || planLoading) {
    return (
      <Layout>
        <div className="max-w-7xl mx-auto space-y-6">
          <Skeleton className="h-8 w-48" />
          <div className="flex gap-6 h-[calc(100vh-200px)]">
            <Skeleton className="w-2/5 h-full" />
            <Skeleton className="w-3/5 h-full" />
          </div>
        </div>
      </Layout>
    )
  }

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

  // Show error if project hasn't been uploaded yet
  if (project.status !== 'uploaded' && project.status !== 'indexed' && project.status !== 'indexing' && project.status !== 'configured' && project.status !== 'enriching' && project.status !== 'enriched') {
    return (
      <Layout>
        <div className="max-w-7xl mx-auto">
          <Link
            to={`/projects/${id}`}
            className="inline-flex items-center text-sm text-gray-500 hover:text-gray-700 mb-4"
          >
            <ArrowLeft className="h-4 w-4 mr-1" />
            Back to Project
          </Link>

          <div className="bg-yellow-50 border border-yellow-200 rounded-lg p-6 text-center">
            <FileSearch className="h-10 w-10 text-yellow-500 mx-auto mb-3" />
            <h3 className="text-lg font-medium text-yellow-800">Source code not uploaded</h3>
            <p className="mt-2 text-sm text-yellow-700">
              Upload source code first to view the index plan.
            </p>
            <Link
              to={`/projects/${id}/upload`}
              className="mt-4 inline-flex items-center px-4 py-2 border border-transparent text-sm font-medium rounded-md text-white bg-blue-600 hover:bg-blue-700"
            >
              Upload Source
            </Link>
          </div>
        </div>
      </Layout>
    )
  }

  const canStartIndexing = project.status === 'uploaded' || project.status === 'indexed' || project.status === 'configured'
  const showIncrementalOption = project.status === 'indexed'

  return (
    <Layout>
      <div className="max-w-7xl mx-auto">
        {/* Header */}
        <div className="flex items-center justify-between mb-6">
          <div className="flex items-center gap-4">
            <Link
              to={`/projects/${id}`}
              className="inline-flex items-center text-sm text-gray-500 hover:text-gray-700"
            >
              <ArrowLeft className="h-4 w-4 mr-1" />
              Back
            </Link>
            <div>
              <h1 className="text-xl font-bold text-gray-900 flex items-center gap-2">
                <FileSearch className="h-5 w-5" />
                Parser Configuration
              </h1>
              <p className="text-sm text-gray-500">
                Configure parsing rules for <strong>{project.name}</strong>
              </p>
            </div>
          </div>

          {/* Action buttons */}
          <div className="flex items-center gap-2">
            {project.status === 'indexing' ? (
              <Link
                to={`/projects/${id}/indexing`}
                className="inline-flex items-center px-4 py-2 border border-transparent text-sm font-medium rounded-md text-white bg-blue-600 hover:bg-blue-700"
              >
                View Progress
              </Link>
            ) : canStartIndexing && (
              <>
                {showIncrementalOption && (
                  <Button
                    variant="outline"
                    onClick={() => handleStartIndexing({ incremental: true })}
                    disabled={startIndexing.isPending}
                  >
                    <RotateCcw className="h-4 w-4 mr-2" />
                    Incremental Index
                  </Button>
                )}
                <Button
                  onClick={() => handleStartIndexing()}
                  loading={startIndexing.isPending}
                >
                  <Play className="h-4 w-4 mr-2" />
                  Start Indexing
                </Button>
              </>
            )}
          </div>
        </div>

        {/* Error state */}
        {planError && (
          <div className="bg-red-50 border border-red-200 rounded-lg p-4 mb-6">
            <div className="flex items-start gap-2">
              <AlertCircle className="h-5 w-5 text-red-500 flex-shrink-0 mt-0.5" />
              <div>
                <h4 className="font-medium text-red-800">Failed to load index plan</h4>
                <p className="text-sm text-red-700 mt-1">
                  {planError instanceof Error ? planError.message : 'An error occurred'}
                </p>
              </div>
            </div>
          </div>
        )}

        {/* 2-Column Layout */}
        {indexPlan && (
          <div className="flex gap-6 h-[calc(100vh-220px)]">
            {/* Left: Config Panel (40%) */}
            <div className="w-2/5 flex-shrink-0">
              <ParserConfigPanel
                projectId={id!}
                onRuleHover={handleRuleHover}
                onRulesChange={handleRulesChange}
              />
            </div>

            {/* Right: File Tree Preview (60%) */}
            <div className="flex-1 min-w-0">
              <FileTreePreview
                plan={indexPlan}
                projectRules={projectRules}
                dynamicNodeTypes={dynamicNodeTypes}
                highlightPatterns={highlightPatterns}
                highlightType={highlightType}
                highlightMatchCount={highlightMatchCount}
                onAddRule={handleAddRule}
              />
            </div>
          </div>
        )}

        {/* Help section */}
        <div className="mt-6 bg-gray-50 rounded-lg p-4">
          <h4 className="text-sm font-medium text-gray-700 mb-2">Parser Types</h4>
          <div className="flex flex-wrap gap-4 text-sm text-gray-600">
            <span className="inline-flex items-center gap-1">
              <span>🔵</span> <strong>Built-in</strong> - TreeSitter parsers
            </span>
            <span className="inline-flex items-center gap-1">
              <span>🟣</span> <strong>Custom</strong> - YAML ast-grep rules
            </span>
            <span className="inline-flex items-center gap-1">
              <span>🟠</span> <strong>Dynamic</strong> - LLM-based extraction
            </span>
            <span className="inline-flex items-center gap-1">
              <span>⚪</span> <strong>None</strong> - Click to add rule
            </span>
          </div>
        </div>
      </div>

      {/* Quick Rule Creation Modal */}
      <QuickRuleModal
        isOpen={isModalOpen}
        onClose={handleCloseModal}
        projectId={id!}
        initialPattern={modalInitialPattern}
        initialLanguage={modalInitialLanguage}
        onRuleCreated={handleRuleCreated}
      />
    </Layout>
  )
}
