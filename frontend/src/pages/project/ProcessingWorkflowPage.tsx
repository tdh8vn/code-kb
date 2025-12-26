import { useParams, Link, useNavigate } from 'react-router-dom'
import { Layout } from '@/components/layout'
import { useProject, useStartIndexing, useStartEnrichmentJob, useIndexingStatus, useCostEstimate } from '@/hooks/useProjects'
import { Button, Skeleton } from '@/components/ui'
import {
  ArrowLeft,
  AlertCircle,
  Play,
  FileSearch,
  Sparkles,
  Settings,
  CheckCircle2,
  Clock,
  ChevronDown,
  ChevronRight,
  Layers,
  FileText,
  RefreshCw,
  DollarSign,
} from 'lucide-react'
import { useState, useEffect } from 'react'

// Step status types
type StepStatus = 'pending' | 'ready' | 'running' | 'completed' | 'error'

export function ProcessingWorkflowPage() {
  const { id } = useParams<{ id: string }>()
  const navigate = useNavigate()
  const { data: projectData, isLoading: projectLoading, refetch: refetchProject } = useProject(id!)
  const { data: indexingJob, refetch: refetchJob } = useIndexingStatus(id!, true)
  const { data: estimate } = useCostEstimate(
    id!,
    projectData?.project?.status === 'uploaded'
  )
  const startIndexing = useStartIndexing()
  const startEnrichmentJob = useStartEnrichmentJob()

  // Step 1 options
  const [enableDynamicNodes, setEnableDynamicNodes] = useState(true)
  const [enableEmbedding, setEnableEmbedding] = useState(true)
  const [showStep1Options, setShowStep1Options] = useState(false)

  // Step 2 options
  const [entityTypes, setEntityTypes] = useState<string[]>(['Class', 'Method', 'Module'])
  const [onlyUnenriched, setOnlyUnenriched] = useState(true)
  const [maxCost, setMaxCost] = useState<number>(100)
  const [showStep2Options, setShowStep2Options] = useState(false)

  // Expanded step state
  const [expandedStep, setExpandedStep] = useState<number>(1)

  // Auto-refresh on status change
  useEffect(() => {
    if (indexingJob?.status === 'completed' || indexingJob?.status === 'failed') {
      refetchProject()
    }
  }, [indexingJob?.status, refetchProject])

  const handleStartIndexing = async () => {
    try {
      await startIndexing.mutateAsync({
        id: id!,
        options: {
          enable_enrichment: false, // Enrichment is separate step now
          enable_embedding: enableEmbedding,
          enable_dynamic_nodes: enableDynamicNodes,
        },
      })
      await refetchJob()
    } catch (error) {
      console.error('Failed to start indexing:', error)
    }
  }

  const handleStartEnrichment = async () => {
    try {
      await startEnrichmentJob.mutateAsync({
        id: id!,
        options: {
          entity_types: entityTypes,
          only_unenriched: onlyUnenriched,
          max_cost: maxCost,
        },
      })
      await refetchJob()
      await refetchProject()
      // Navigate to progress page to monitor the background job
      navigate(`/projects/${id}/indexing`)
    } catch (error) {
      console.error('Failed to start enrichment:', error)
    }
  }

  if (projectLoading) {
    return (
      <Layout>
        <div className="max-w-4xl mx-auto space-y-6">
          <Skeleton className="h-8 w-48" />
          <Skeleton className="h-64 w-full" />
        </div>
      </Layout>
    )
  }

  if (!projectData?.project) {
    return (
      <Layout>
        <div className="max-w-4xl mx-auto">
          <div className="bg-red-50 border border-red-200 rounded-lg p-6 text-center">
            <AlertCircle className="h-10 w-10 text-red-500 mx-auto mb-3" />
            <h3 className="text-lg font-medium text-red-800">Project not found</h3>
          </div>
        </div>
      </Layout>
    )
  }

  const { project } = projectData

  // Determine step statuses based on project status
  const getStep1Status = (): StepStatus => {
    if (project.status === 'created') return 'pending'
    if (project.status === 'uploaded') return 'ready'
    if (project.status === 'indexing') return 'running'
    if (['indexed', 'configured', 'enriching', 'enriched'].includes(project.status)) return 'completed'
    if (project.status === 'error') return 'error'
    return 'pending'
  }

  const getStep2Status = (): StepStatus => {
    if (!['indexed', 'configured', 'enriching', 'enriched'].includes(project.status)) return 'pending'
    if (project.status === 'indexed' || project.status === 'configured') return 'ready'
    if (project.status === 'enriching') return 'running'
    if (project.status === 'enriched') return 'completed'
    return 'pending'
  }

  const step1Status = getStep1Status()
  const step2Status = getStep2Status()

  const getStatusBadge = (status: StepStatus) => {
    switch (status) {
      case 'completed':
        return (
          <span className="flex items-center gap-1 text-green-600 bg-green-50 px-2 py-1 rounded-full text-sm">
            <CheckCircle2 className="h-4 w-4" />
            Completed
          </span>
        )
      case 'running':
        return (
          <span className="flex items-center gap-1 text-blue-600 bg-blue-50 px-2 py-1 rounded-full text-sm">
            <RefreshCw className="h-4 w-4 animate-spin" />
            Running
          </span>
        )
      case 'ready':
        return (
          <span className="flex items-center gap-1 text-yellow-600 bg-yellow-50 px-2 py-1 rounded-full text-sm">
            <Clock className="h-4 w-4" />
            Ready
          </span>
        )
      case 'error':
        return (
          <span className="flex items-center gap-1 text-red-600 bg-red-50 px-2 py-1 rounded-full text-sm">
            <AlertCircle className="h-4 w-4" />
            Error
          </span>
        )
      default:
        return (
          <span className="flex items-center gap-1 text-gray-500 bg-gray-100 px-2 py-1 rounded-full text-sm">
            <Clock className="h-4 w-4" />
            Pending
          </span>
        )
    }
  }

  return (
    <Layout>
      <div className="max-w-4xl mx-auto">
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
          <h1 className="text-2xl font-bold text-gray-900">Processing Workflow</h1>
          <p className="mt-1 text-gray-500">
            2-step workflow to process <strong>{project.name}</strong>
          </p>
        </div>

        {/* Workflow Overview */}
        <div className="mb-6 bg-gradient-to-r from-blue-50 to-purple-50 border border-blue-200 rounded-lg p-4">
          <div className="flex items-center justify-between">
            <div>
              <h3 className="font-medium text-blue-900">Workflow Progress</h3>
              <p className="text-sm text-blue-700 mt-1">
                {step1Status === 'completed' && step2Status === 'completed'
                  ? 'All steps completed!'
                  : step1Status === 'completed'
                    ? 'Ready for enrichment'
                    : 'Start with indexing'}
              </p>
            </div>
            <div className="flex items-center gap-2">
              <div className={`w-8 h-8 rounded-full flex items-center justify-center ${
                step1Status === 'completed' ? 'bg-green-500 text-white' :
                step1Status === 'running' ? 'bg-blue-500 text-white' :
                'bg-gray-300 text-gray-600'
              }`}>
                1
              </div>
              <div className={`w-12 h-1 ${step1Status === 'completed' ? 'bg-green-500' : 'bg-gray-300'}`} />
              <div className={`w-8 h-8 rounded-full flex items-center justify-center ${
                step2Status === 'completed' ? 'bg-green-500 text-white' :
                step2Status === 'running' ? 'bg-blue-500 text-white' :
                step1Status === 'completed' ? 'bg-purple-500 text-white' :
                'bg-gray-300 text-gray-600'
              }`}>
                2
              </div>
            </div>
          </div>
        </div>

        {/* Step 1: Index */}
        <div className="mb-4 bg-white border border-gray-200 rounded-lg overflow-hidden">
          <button
            onClick={() => setExpandedStep(expandedStep === 1 ? 0 : 1)}
            className="w-full p-4 flex items-center justify-between hover:bg-gray-50"
          >
            <div className="flex items-center gap-3">
              <div className={`p-2 rounded-lg ${
                step1Status === 'completed' ? 'bg-green-100 text-green-600' :
                step1Status === 'running' ? 'bg-blue-100 text-blue-600' :
                'bg-gray-100 text-gray-600'
              }`}>
                <FileSearch className="h-5 w-5" />
              </div>
              <div className="text-left">
                <h3 className="font-medium text-gray-900">Step 1: Index</h3>
                <p className="text-sm text-gray-500">Parse AST + Create Dynamic Nodes</p>
              </div>
            </div>
            <div className="flex items-center gap-3">
              {getStatusBadge(step1Status)}
              {expandedStep === 1 ? <ChevronDown className="h-5 w-5 text-gray-400" /> : <ChevronRight className="h-5 w-5 text-gray-400" />}
            </div>
          </button>

          {expandedStep === 1 && (
            <div className="border-t border-gray-200 p-4 bg-gray-50">
              {/* Step 1 Description */}
              <p className="text-sm text-gray-600 mb-4">
                This step parses your source code using Tree-sitter to extract Classes, Methods, and Modules.
                It also creates Dynamic Nodes (like Views, Controllers) based on configured rules.
              </p>

              {/* Cost Estimate for Step 1 */}
              {estimate && step1Status === 'ready' && (
                <div className="mb-4 p-3 bg-white border border-gray-200 rounded-lg">
                  <div className="flex items-center gap-2 text-sm">
                    <DollarSign className="h-4 w-4 text-gray-500" />
                    <span className="text-gray-600">Estimated:</span>
                    <span className="font-medium">{estimate.total_files} files</span>
                    <span className="text-gray-400">|</span>
                    <span className="font-medium">${estimate.estimated_llm_cost?.toFixed(4) || '0.00'}</span>
                  </div>
                </div>
              )}

              {/* Step 1 Options */}
              <button
                onClick={() => setShowStep1Options(!showStep1Options)}
                className="flex items-center gap-2 text-sm text-gray-600 hover:text-gray-900 mb-3"
              >
                <Settings className="h-4 w-4" />
                Options
                {showStep1Options ? <ChevronDown className="h-4 w-4" /> : <ChevronRight className="h-4 w-4" />}
              </button>

              {showStep1Options && (
                <div className="mb-4 p-3 bg-white border border-gray-200 rounded-lg space-y-3">
                  <label className="flex items-center gap-2">
                    <input
                      type="checkbox"
                      checked={enableDynamicNodes}
                      onChange={(e) => setEnableDynamicNodes(e.target.checked)}
                      className="rounded border-gray-300"
                      disabled={step1Status !== 'ready'}
                    />
                    <span className="text-sm">Enable Dynamic Node creation (LLM)</span>
                  </label>
                  <label className="flex items-center gap-2">
                    <input
                      type="checkbox"
                      checked={enableEmbedding}
                      onChange={(e) => setEnableEmbedding(e.target.checked)}
                      className="rounded border-gray-300"
                      disabled={step1Status !== 'ready'}
                    />
                    <span className="text-sm">Generate embeddings for semantic search</span>
                  </label>
                </div>
              )}

              {/* Step 1 Actions */}
              <div className="flex items-center gap-3">
                {step1Status === 'ready' && (
                  <Button
                    onClick={handleStartIndexing}
                    disabled={startIndexing.isPending}
                    className="bg-blue-600 hover:bg-blue-700 text-white"
                  >
                    {startIndexing.isPending ? (
                      <>
                        <RefreshCw className="h-4 w-4 mr-2 animate-spin" />
                        Starting...
                      </>
                    ) : (
                      <>
                        <Play className="h-4 w-4 mr-2" />
                        Start Indexing
                      </>
                    )}
                  </Button>
                )}
                {step1Status === 'running' && (
                  <Link
                    to={`/projects/${id}/indexing`}
                    className="inline-flex items-center px-4 py-2 bg-blue-600 text-white rounded-md hover:bg-blue-700"
                  >
                    <RefreshCw className="h-4 w-4 mr-2 animate-spin" />
                    View Progress
                  </Link>
                )}
                {step1Status === 'completed' && (
                  <Button
                    onClick={handleStartIndexing}
                    disabled={startIndexing.isPending}
                    variant="outline"
                  >
                    <RefreshCw className="h-4 w-4 mr-2" />
                    Re-index
                  </Button>
                )}
                <Link
                  to={`/projects/${id}/dynamic-node-types`}
                  className="inline-flex items-center px-4 py-2 border border-gray-300 text-gray-700 rounded-md hover:bg-gray-50"
                >
                  <Layers className="h-4 w-4 mr-2" />
                  Configure Dynamic Node Types
                </Link>
              </div>

              {/* Step 1 Progress Info */}
              {indexingJob && step1Status === 'running' && (
                <div className="mt-4 p-3 bg-blue-50 border border-blue-200 rounded-lg">
                  <div className="flex items-center justify-between text-sm">
                    <span className="text-blue-700">Stage: {indexingJob.current_stage}</span>
                    <span className="text-blue-700">
                      {indexingJob.processed_files || 0} / {indexingJob.total_files || 0}
                    </span>
                  </div>
                  <div className="mt-2 h-2 bg-blue-200 rounded-full overflow-hidden">
                    <div
                      className="h-full bg-blue-600 transition-all"
                      style={{
                        width: `${indexingJob.total_files ? ((indexingJob.processed_files || 0) / indexingJob.total_files) * 100 : 0}%`
                      }}
                    />
                  </div>
                </div>
              )}
            </div>
          )}
        </div>

        {/* Step 2: Enrich */}
        <div className="mb-4 bg-white border border-gray-200 rounded-lg overflow-hidden">
          <button
            onClick={() => setExpandedStep(expandedStep === 2 ? 0 : 2)}
            className="w-full p-4 flex items-center justify-between hover:bg-gray-50"
          >
            <div className="flex items-center gap-3">
              <div className={`p-2 rounded-lg ${
                step2Status === 'completed' ? 'bg-green-100 text-green-600' :
                step2Status === 'running' ? 'bg-purple-100 text-purple-600' :
                step2Status === 'ready' ? 'bg-purple-100 text-purple-600' :
                'bg-gray-100 text-gray-400'
              }`}>
                <Sparkles className="h-5 w-5" />
              </div>
              <div className="text-left">
                <h3 className={`font-medium ${step2Status === 'pending' ? 'text-gray-400' : 'text-gray-900'}`}>
                  Step 2: Enrich
                </h3>
                <p className={`text-sm ${step2Status === 'pending' ? 'text-gray-400' : 'text-gray-500'}`}>
                  LLM-powered metadata enrichment
                </p>
              </div>
            </div>
            <div className="flex items-center gap-3">
              {getStatusBadge(step2Status)}
              {expandedStep === 2 ? <ChevronDown className="h-5 w-5 text-gray-400" /> : <ChevronRight className="h-5 w-5 text-gray-400" />}
            </div>
          </button>

          {expandedStep === 2 && (
            <div className="border-t border-gray-200 p-4 bg-gray-50">
              {step2Status === 'pending' ? (
                <div className="text-center py-6">
                  <AlertCircle className="h-10 w-10 text-gray-400 mx-auto mb-2" />
                  <p className="text-gray-500">Complete Step 1 first before enrichment</p>
                </div>
              ) : (
                <>
                  {/* Step 2 Description */}
                  <p className="text-sm text-gray-600 mb-4">
                    Enrich code entities with LLM-generated metadata like business purpose, complexity analysis,
                    and architectural role. Configure templates to customize what data is extracted.
                  </p>

                  {/* Step 2 Options */}
                  <button
                    onClick={() => setShowStep2Options(!showStep2Options)}
                    className="flex items-center gap-2 text-sm text-gray-600 hover:text-gray-900 mb-3"
                  >
                    <Settings className="h-4 w-4" />
                    Options
                    {showStep2Options ? <ChevronDown className="h-4 w-4" /> : <ChevronRight className="h-4 w-4" />}
                  </button>

                  {showStep2Options && (
                    <div className="mb-4 p-3 bg-white border border-gray-200 rounded-lg space-y-4">
                      <div>
                        <label className="block text-sm font-medium text-gray-700 mb-2">Entity Types</label>
                        <div className="flex gap-3">
                          {['Class', 'Method', 'Module', 'File'].map((type) => (
                            <label key={type} className="flex items-center gap-2">
                              <input
                                type="checkbox"
                                checked={entityTypes.includes(type)}
                                onChange={(e) => {
                                  if (e.target.checked) {
                                    setEntityTypes([...entityTypes, type])
                                  } else {
                                    setEntityTypes(entityTypes.filter((t) => t !== type))
                                  }
                                }}
                                className="rounded border-gray-300"
                                disabled={step2Status !== 'ready'}
                              />
                              <span className="text-sm">{type}</span>
                            </label>
                          ))}
                        </div>
                      </div>
                      <label className="flex items-center gap-2">
                        <input
                          type="checkbox"
                          checked={onlyUnenriched}
                          onChange={(e) => setOnlyUnenriched(e.target.checked)}
                          className="rounded border-gray-300"
                          disabled={step2Status !== 'ready'}
                        />
                        <span className="text-sm">Only enrich entities not yet enriched</span>
                      </label>
                      <div>
                        <label className="block text-sm font-medium text-gray-700 mb-1">Max Cost (USD)</label>
                        <input
                          type="number"
                          value={maxCost}
                          onChange={(e) => setMaxCost(Number(e.target.value))}
                          className="w-32 px-3 py-1.5 border border-gray-300 rounded-md text-sm"
                          min={1}
                          step={10}
                          disabled={step2Status !== 'ready'}
                        />
                      </div>
                    </div>
                  )}

                  {/* Step 2 Actions */}
                  <div className="flex items-center gap-3">
                    {step2Status === 'ready' && (
                      <Button
                        onClick={handleStartEnrichment}
                        disabled={startEnrichmentJob.isPending || entityTypes.length === 0}
                        className="bg-purple-600 hover:bg-purple-700 text-white"
                      >
                        {startEnrichmentJob.isPending ? (
                          <>
                            <RefreshCw className="h-4 w-4 mr-2 animate-spin" />
                            Starting...
                          </>
                        ) : (
                          <>
                            <Sparkles className="h-4 w-4 mr-2" />
                            Start Enrichment
                          </>
                        )}
                      </Button>
                    )}
                    {step2Status === 'running' && (
                      <Link
                        to={`/projects/${id}/indexing`}
                        className="inline-flex items-center px-4 py-2 bg-purple-600 text-white rounded-md hover:bg-purple-700"
                      >
                        <RefreshCw className="h-4 w-4 mr-2 animate-spin" />
                        View Progress
                      </Link>
                    )}
                    {step2Status === 'completed' && (
                      <Button
                        onClick={handleStartEnrichment}
                        disabled={startEnrichmentJob.isPending}
                        variant="outline"
                      >
                        <RefreshCw className="h-4 w-4 mr-2" />
                        Re-enrich
                      </Button>
                    )}
                    <Link
                      to={`/projects/${id}/enrichment-templates`}
                      className="inline-flex items-center px-4 py-2 border border-gray-300 text-gray-700 rounded-md hover:bg-gray-50"
                    >
                      <FileText className="h-4 w-4 mr-2" />
                      Configure Templates
                    </Link>
                    <Link
                      to={`/projects/${id}/enrichment-rules`}
                      className="inline-flex items-center px-4 py-2 border border-gray-300 text-gray-700 rounded-md hover:bg-gray-50"
                    >
                      <Settings className="h-4 w-4 mr-2" />
                      Configure Rules
                    </Link>
                  </div>
                </>
              )}
            </div>
          )}
        </div>

        {/* Help Section */}
        <div className="bg-gray-50 rounded-lg p-4">
          <h4 className="text-sm font-medium text-gray-700 mb-2">Understanding the Workflow</h4>
          <div className="grid grid-cols-2 gap-4 text-sm text-gray-600">
            <div>
              <h5 className="font-medium text-gray-700 mb-1">Step 1: Index</h5>
              <ul className="space-y-1">
                <li>- Parse source code with Tree-sitter AST</li>
                <li>- Extract Classes, Methods, Modules</li>
                <li>- Create Dynamic Nodes (Views, Controllers)</li>
                <li>- Generate embeddings for semantic search</li>
              </ul>
            </div>
            <div>
              <h5 className="font-medium text-gray-700 mb-1">Step 2: Enrich</h5>
              <ul className="space-y-1">
                <li>- Add business context to code entities</li>
                <li>- Extract complexity metrics</li>
                <li>- Identify architectural patterns</li>
                <li>- Generate documentation summaries</li>
              </ul>
            </div>
          </div>
        </div>
      </div>
    </Layout>
  )
}
