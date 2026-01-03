import { useParams, useNavigate, Link } from 'react-router-dom'
import { Layout } from '@/components/layout'
import { useProject, useDeleteProject } from '@/hooks/useProjects'
import { Button, Skeleton } from '@/components/ui'
import { StageIndicatorCompact } from '@/components/indexing'
import { FeatureMappingDialog } from '@/components/features'
import { ExportAnalysisButton } from '@/components/export'
import {
  ArrowLeft,
  Upload,
  Play,
  Trash2,
  AlertCircle,
  FolderOpen,
  Clock,
  FileCode,
  Network,
  FileEdit,
  Layers,
  FileText,
  CheckCircle2,
  Lock,
  Sparkles,
  FileSearch,
  Target,
  Tag,
  FileSpreadsheet,
  Database,
  Bot,
} from 'lucide-react'
import { formatDistanceToNow } from 'date-fns'
import { useState } from 'react'
import { Modal } from '@/components/ui/Modal'

export function ProjectDetailPage() {
  const { id } = useParams<{ id: string }>()
  const navigate = useNavigate()
  const { data, isLoading, error } = useProject(id!)
  const deleteProject = useDeleteProject()
  const [showDeleteModal, setShowDeleteModal] = useState(false)
  const [showFeatureDialog, setShowFeatureDialog] = useState(false)

  const handleDelete = async () => {
    if (!id) return
    try {
      await deleteProject.mutateAsync(id)
      navigate('/dashboard')
    } catch (error) {
      console.error('Failed to delete project:', error)
    }
  }

  if (isLoading) {
    return (
      <Layout>
        <div className="space-y-6">
          <Skeleton className="h-10 w-64" />
          <Skeleton className="h-40 w-full" />
          <Skeleton className="h-60 w-full" />
        </div>
      </Layout>
    )
  }

  if (error || !data?.project) {
    return (
      <Layout>
        <div className="bg-red-50 border border-red-200 rounded-lg p-6 text-center">
          <AlertCircle className="h-10 w-10 text-red-500 mx-auto mb-3" />
          <h3 className="text-lg font-medium text-red-800">Failed to load project</h3>
          <p className="mt-1 text-sm text-red-600">
            {error instanceof Error ? error.message : 'Project not found'}
          </p>
          <Button variant="outline" onClick={() => navigate('/dashboard')} className="mt-4">
            <ArrowLeft className="h-4 w-4 mr-2" />
            Back to Dashboard
          </Button>
        </div>
      </Layout>
    )
  }

  const { project, latest_job } = data

  // Status mapping for next action (4-step workflow)
  // ProjectStatus: 'created' | 'uploading' | 'uploaded' | 'indexing' | 'indexed' | 'configured' | 'enriching' | 'enriched' | 'error' | 'deleted'
  // Step 1 (Setup): created, uploading, uploaded
  // Step 2 (Index): indexing, indexed
  // Step 3 (Enrichment): configured, enriching
  // Step 4 (Explorer): enriched
  const statusActions = {
    created: { action: 'Upload Source', icon: Upload, to: `/projects/${id}/upload` },
    uploading: { action: 'View Upload', icon: Upload, to: `/projects/${id}/upload` },
    uploaded: { action: 'Start Indexing', icon: Play, to: `/projects/${id}/workflow` },
    indexing: { action: 'View Progress', icon: Sparkles, to: `/projects/${id}/indexing` },
    indexed: { action: 'Start Enrichment', icon: Sparkles, to: `/projects/${id}/workflow` },
    configured: { action: 'Start Enrichment', icon: Sparkles, to: `/projects/${id}/workflow` },
    enriching: { action: 'View Progress', icon: Sparkles, to: `/projects/${id}/indexing` },
    enriched: { action: 'View Graph', icon: Network, to: `/projects/${id}/graph` },
    error: { action: 'Retry', icon: Play, to: `/projects/${id}/workflow` },
    deleted: { action: 'Back to Projects', icon: ArrowLeft, to: '/dashboard' },
  }

  const nextAction = statusActions[project.status as keyof typeof statusActions]

  return (
    <Layout>
      <div className="max-w-4xl mx-auto">
        {/* Back button */}
        <Link
          to="/dashboard"
          className="inline-flex items-center text-sm text-gray-500 hover:text-gray-700 mb-4"
        >
          <ArrowLeft className="h-4 w-4 mr-1" />
          Back to Projects
        </Link>

        {/* Project Header */}
        <div className="bg-white rounded-lg border border-gray-200 p-6 mb-6">
          <div className="flex items-start justify-between">
            <div className="flex items-start gap-4">
              <div className="p-3 bg-blue-100 rounded-lg">
                <FolderOpen className="h-8 w-8 text-blue-600" />
              </div>
              <div>
                <h1 className="text-2xl font-bold text-gray-900">{project.name}</h1>
                {project.description && (
                  <p className="mt-1 text-gray-500">{project.description}</p>
                )}
                <div className="flex items-center gap-4 mt-2 text-sm text-gray-500">
                  <span className="flex items-center gap-1">
                    <Clock className="h-4 w-4" />
                    Created {formatDistanceToNow(new Date(project.created_at), { addSuffix: true })}
                  </span>
                </div>
              </div>
            </div>

            <div className="flex items-center gap-2">
              <Button
                variant="ghost"
                size="sm"
                onClick={() => setShowDeleteModal(true)}
              >
                <Trash2 className="h-4 w-4 text-red-500" />
              </Button>
            </div>
          </div>

          {/* Status and next action */}
          <div className="mt-6 pt-6 border-t border-gray-200">
            <div className="flex items-center justify-between">
              <div>
                <p className="text-sm text-gray-500 mb-1">Current Status</p>
                <div className="flex items-center gap-3">
                  <span className="text-lg font-medium text-gray-900 capitalize">
                    {project.status}
                  </span>
                  {latest_job && ['indexing', 'indexed', 'error'].includes(project.status) && (
                    <StageIndicatorCompact currentStatus={latest_job.status} />
                  )}
                </div>
              </div>
              {nextAction && (
                <Button onClick={() => navigate(nextAction.to)}>
                  <nextAction.icon className="h-4 w-4 mr-2" />
                  {nextAction.action}
                </Button>
              )}
            </div>
          </div>
        </div>

        {/* Quick Stats */}
        {latest_job && (
          <div className="grid grid-cols-3 gap-4 mb-6">
            <div className="bg-white rounded-lg border border-gray-200 p-4">
              <div className="flex items-center gap-2 text-gray-500 mb-1">
                <FileCode className="h-4 w-4" />
                <span className="text-sm">Files</span>
              </div>
              <div className="text-2xl font-bold text-gray-900">
                {latest_job.total_files || '-'}
              </div>
            </div>
            <div className="bg-white rounded-lg border border-gray-200 p-4">
              <div className="flex items-center gap-2 text-gray-500 mb-1">
                <Network className="h-4 w-4" />
                <span className="text-sm">Entities</span>
              </div>
              <div className="text-2xl font-bold text-gray-900">
                {latest_job.total_entities || '-'}
              </div>
            </div>
            <div className="bg-white rounded-lg border border-gray-200 p-4">
              <div className="flex items-center gap-2 text-gray-500 mb-1">
                <Clock className="h-4 w-4" />
                <span className="text-sm">Last Indexed</span>
              </div>
              <div className="text-lg font-medium text-gray-900">
                {latest_job.completed_at
                  ? formatDistanceToNow(new Date(latest_job.completed_at), { addSuffix: true })
                  : '-'}
              </div>
            </div>
          </div>
        )}

        {/* Workflow Steps - 4 Step Workflow */}
        {/* ProjectStatus: 'created' | 'uploading' | 'uploaded' | 'indexing' | 'indexed' | 'configured' | 'enriching' | 'enriched' | 'error' */}
        {/*
          Step 1 SETUP: Upload + Settings + Agent.md + Features
          Step 2 INDEX: Dynamic Nodes Settings + Index Plan + Start Index
          Step 3 ENRICHMENT: Templates + Rules + Enrichment Plan + Start Enrichment
          Step 4 EXPLORER: View Graph (Coming soon)
        */}
        <div className="space-y-4">
          {/* Step 1: Setup */}
          <WorkflowSection
            step={1}
            title="Setup"
            description="Upload source code and configure project settings"
            isComplete={!['created', 'uploading'].includes(project.status)}
            isActive={['created', 'uploading'].includes(project.status)}
          >
            <div className="grid grid-cols-3 gap-3">
              <ActionCard
                icon={Upload}
                label="Upload Source"
                description="Upload ZIP or connect Git"
                onClick={() => navigate(`/projects/${id}/upload`)}
                isComplete={!['created', 'uploading'].includes(project.status)}
                isActive={project.status === 'uploading'}
              />
              <ActionCard
                icon={FileText}
                label="Agent Config"
                description="Project context & settings"
                onClick={() => navigate(`/projects/${id}/post-index-config`)}
                color="purple"
              />
              <ActionCard
                icon={Layers}
                label="Features"
                description="Business domains"
                onClick={() => setShowFeatureDialog(true)}
                color="purple"
              />
            </div>
          </WorkflowSection>

          {/* Step 2: Index */}
          <WorkflowSection
            step={2}
            title="Index"
            description="Parse source code with Tree-sitter AST and create Dynamic Nodes"
            isComplete={['indexed', 'configured', 'enriching', 'enriched'].includes(project.status)}
            isActive={['uploaded', 'indexing'].includes(project.status)}
            isDisabled={['created', 'uploading'].includes(project.status)}
          >
            <div className="mb-3">
              <h4 className="text-xs font-semibold text-gray-500 uppercase tracking-wider mb-2">Settings</h4>
              <div className="grid grid-cols-1 gap-3">
                <ActionCard
                  icon={Layers}
                  label="Dynamic Node Types"
                  description="Configure rules for extracting configs, docs, SQL files as nodes"
                  onClick={() => navigate(`/projects/${id}/dynamic-node-types`)}
                  isDisabled={['created', 'uploading'].includes(project.status)}
                  color="blue"
                  fullWidth
                />
              </div>
            </div>
            <div className="grid grid-cols-3 gap-3">
              <ActionCard
                icon={FileSearch}
                label="Index Plan"
                description="Preview files to be indexed"
                onClick={() => navigate(`/projects/${id}/index-plan`)}
                isDisabled={['created', 'uploading'].includes(project.status)}
                isComplete={['indexing', 'indexed', 'configured', 'enriching', 'enriched'].includes(project.status)}
                color="blue"
              />
              <ActionCard
                icon={project.status === 'indexing' ? Sparkles : Play}
                label={project.status === 'indexing' ? 'Indexing...' : ['indexed', 'configured', 'enriching', 'enriched'].includes(project.status) ? 'Re-index' : 'Start Index'}
                description={project.status === 'indexing' ? 'Parsing in progress...' : ['indexed', 'configured', 'enriching', 'enriched'].includes(project.status) ? 'Run indexing again' : 'Parse code and create nodes'}
                onClick={() => navigate(`/projects/${id}/workflow`)}
                isDisabled={['created', 'uploading'].includes(project.status)}
                isComplete={['indexed', 'configured', 'enriching', 'enriched'].includes(project.status)}
                isActive={project.status === 'indexing'}
                color="blue"
              />
              <ActionCard
                icon={Network}
                label="View Progress"
                description="Monitor indexing status"
                onClick={() => navigate(`/projects/${id}/indexing`)}
                isDisabled={['created', 'uploading', 'uploaded'].includes(project.status)}
                color="blue"
              />
            </div>
          </WorkflowSection>

          {/* Step 3: Enrichment (Two-Step Flow) */}
          <WorkflowSection
            step={3}
            title="Enrichment"
            description="Two-Step LLM Enrichment: Classification → Deep Enrichment"
            isComplete={project.status === 'enriched'}
            isActive={['indexed', 'configured', 'enriching'].includes(project.status)}
            isDisabled={['created', 'uploading', 'uploaded', 'indexing'].includes(project.status)}
          >
            {/* Two-Step Flow Info */}
            <div className="mb-4 p-3 bg-purple-50 border border-purple-200 rounded-lg">
              <div className="flex items-center gap-2 mb-2">
                <Layers className="h-4 w-4 text-purple-600" />
                <span className="text-sm font-medium text-purple-900">Two-Step Enrichment Flow</span>
              </div>
              <div className="flex items-center gap-2 text-xs text-purple-700">
                <span className="px-2 py-0.5 bg-purple-100 rounded">Step 1: Classification</span>
                <span className="text-purple-400">→</span>
                <span className="px-2 py-0.5 bg-purple-100 rounded">Step 2: Deep Enrichment</span>
              </div>
            </div>

            {/* Step 1: Classification Settings */}
            <div className="mb-3">
              <h4 className="text-xs font-semibold text-gray-500 uppercase tracking-wider mb-2">
                Step 1: Classification
              </h4>
              <div className="grid grid-cols-1 gap-3">
                <ActionCard
                  icon={Tag}
                  label="Classification Templates"
                  description="Define node type classifications (Entity, Service, Controller, etc.)"
                  onClick={() => navigate(`/projects/${id}/classification-templates`)}
                  isDisabled={['created', 'uploading', 'uploaded', 'indexing'].includes(project.status)}
                  color="purple"
                  fullWidth
                />
              </div>
            </div>

            {/* Step 2: Deep Enrichment Settings */}
            <div className="mb-3">
              <h4 className="text-xs font-semibold text-gray-500 uppercase tracking-wider mb-2">
                Step 2: Deep Enrichment
              </h4>
              <div className="grid grid-cols-2 gap-3">
                <ActionCard
                  icon={FileEdit}
                  label="Enrichment Templates"
                  description="Define fields to extract from code"
                  onClick={() => navigate(`/projects/${id}/enrichment-templates`)}
                  isDisabled={['created', 'uploading', 'uploaded', 'indexing'].includes(project.status)}
                  color="purple"
                />
                <ActionCard
                  icon={FileEdit}
                  label="Enrichment Rules"
                  description="Map classifications to templates"
                  onClick={() => navigate(`/projects/${id}/enrichment-rules`)}
                  isDisabled={['created', 'uploading', 'uploaded', 'indexing'].includes(project.status)}
                  color="purple"
                />
              </div>
            </div>

            {/* Actions */}
            <div className="grid grid-cols-3 gap-3">
              <ActionCard
                icon={Target}
                label="Enrichment Plan"
                description="Preview enrichment strategy"
                onClick={() => navigate(`/projects/${id}/enrichment-plan`)}
                isDisabled={['created', 'uploading', 'uploaded', 'indexing'].includes(project.status)}
                isComplete={['enriching', 'enriched'].includes(project.status)}
                color="purple"
              />
              <ActionCard
                icon={project.status === 'enriching' ? Sparkles : Play}
                label={project.status === 'enriching' ? 'Enriching...' : project.status === 'enriched' ? 'Re-enrich' : 'Start Enrichment'}
                description={project.status === 'enriching' ? 'LLM enrichment in progress...' : project.status === 'enriched' ? 'Run enrichment again' : 'Run two-step enrichment'}
                onClick={() => navigate(`/projects/${id}/workflow`)}
                isDisabled={['created', 'uploading', 'uploaded', 'indexing'].includes(project.status)}
                isComplete={project.status === 'enriched'}
                isActive={project.status === 'enriching'}
                color="purple"
              />
              <ActionCard
                icon={Network}
                label="View Progress"
                description="Monitor enrichment status"
                onClick={() => navigate(`/projects/${id}/indexing`)}
                isDisabled={['created', 'uploading', 'uploaded', 'indexing', 'indexed', 'configured'].includes(project.status)}
                color="purple"
              />
            </div>
          </WorkflowSection>

          {/* Step 4: Embedding */}
          <WorkflowSection
            step={4}
            title="Embedding"
            description="Generate vector embeddings for semantic search using voyage-3.5"
            isComplete={false}
            isActive={project.status === 'enriched'}
            isDisabled={!['enriched'].includes(project.status)}
          >
            {/* Info box */}
            <div className="mb-4 p-3 bg-cyan-50 border border-cyan-200 rounded-lg">
              <div className="flex items-center gap-2 mb-2">
                <Database className="h-4 w-4 text-cyan-600" />
                <span className="text-sm font-medium text-cyan-900">Summary Embedding (voyage-3.5)</span>
              </div>
              <p className="text-xs text-cyan-700">
                Generates 1024-dim embeddings from enriched summaries for semantic code search.
                Embeds both SummaryChunks and parent nodes (Function, Class, Module).
              </p>
            </div>

            <div className="grid grid-cols-1 gap-3">
              <ActionCard
                icon={Database}
                label="Manage Embeddings"
                description="View stats, generate embeddings for semantic search"
                onClick={() => navigate(`/projects/${id}/embedding`)}
                isDisabled={!['enriched'].includes(project.status)}
                color="blue"
                fullWidth
              />
            </div>
            {!['enriched'].includes(project.status) && (
              <div className="mt-3 text-center">
                <span className="text-xs text-gray-400 bg-gray-100 px-2 py-1 rounded">Complete enrichment first</span>
              </div>
            )}
          </WorkflowSection>

          {/* Step 5: Explorer */}
          <WorkflowSection
            step={5}
            title="Explorer"
            description="Browse and query your code knowledge graph"
            isComplete={false}
            isActive={project.status === 'enriched'}
            isDisabled={!['enriched'].includes(project.status)}
          >
            <div className="grid grid-cols-2 gap-3">
              <ActionCard
                icon={Network}
                label="View Graph"
                description="Explore code relationships and entities"
                onClick={() => navigate(`/projects/${id}/graph`)}
                isDisabled={!['enriched'].includes(project.status)}
                color="green"
              />
              <ActionCard
                icon={FileSpreadsheet}
                label="Export Analysis"
                description="Download Excel report for estimation"
                onClick={() => {}}
                isDisabled={!['enriched'].includes(project.status)}
                color="green"
              />
            </div>
            {/* Export Analysis Button with full options */}
            {['enriched'].includes(project.status) && id && (
              <div className="mt-4 pt-4 border-t border-gray-200">
                <ExportAnalysisButton projectId={id} />
              </div>
            )}
            {!['enriched'].includes(project.status) && (
              <div className="mt-3 text-center">
                <span className="text-xs text-gray-400 bg-gray-100 px-2 py-1 rounded">Complete enrichment first</span>
              </div>
            )}
          </WorkflowSection>

          {/* Step 6: AI Integration */}
          <WorkflowSection
            step={6}
            title="AI Integration"
            description="Connect AI coding assistants to your knowledge graph via MCP"
            isComplete={false}
            isActive={project.status === 'enriched'}
            isDisabled={!['enriched'].includes(project.status)}
          >
            {/* Info box */}
            <div className="mb-4 p-3 bg-indigo-50 border border-indigo-200 rounded-lg">
              <div className="flex items-center gap-2 mb-2">
                <Bot className="h-4 w-4 text-indigo-600" />
                <span className="text-sm font-medium text-indigo-900">Model Context Protocol (MCP)</span>
              </div>
              <p className="text-xs text-indigo-700">
                Enable AI tools like Claude Code, Cursor, Continue, and Cline to search your codebase
                using semantic search and graph relationships.
              </p>
            </div>

            <div className="grid grid-cols-1 gap-3">
              <ActionCard
                icon={Bot}
                label="MCP Settings"
                description="Manage tokens and configure AI tool integration"
                onClick={() => navigate(`/projects/${id}/mcp`)}
                isDisabled={!['enriched'].includes(project.status)}
                color="blue"
                fullWidth
              />
            </div>
            {!['enriched'].includes(project.status) && (
              <div className="mt-3 text-center">
                <span className="text-xs text-gray-400 bg-gray-100 px-2 py-1 rounded">Complete enrichment first</span>
              </div>
            )}
          </WorkflowSection>
        </div>

        {/* Delete Confirmation Modal */}
        <Modal
          open={showDeleteModal}
          onOpenChange={setShowDeleteModal}
          title="Delete Project"
          description="Are you sure you want to delete this project? This action cannot be undone."
        >
          <div className="flex justify-end gap-3 mt-6">
            <Button variant="secondary" onClick={() => setShowDeleteModal(false)}>
              Cancel
            </Button>
            <Button
              variant="danger"
              onClick={handleDelete}
              loading={deleteProject.isPending}
            >
              Delete Project
            </Button>
          </div>
        </Modal>

        {/* Feature Mapping Dialog */}
        {id && (
          <FeatureMappingDialog
            projectId={id}
            open={showFeatureDialog}
            onOpenChange={setShowFeatureDialog}
          />
        )}
      </div>
    </Layout>
  )
}

// Workflow Section Component
interface WorkflowSectionProps {
  step: number
  title: string
  description: string
  isComplete?: boolean
  isActive?: boolean
  isDisabled?: boolean
  children: React.ReactNode
}

function WorkflowSection({
  step,
  title,
  description,
  isComplete,
  isActive,
  isDisabled,
  children,
}: WorkflowSectionProps) {
  return (
    <div
      className={`bg-white rounded-lg border p-5 transition-all ${
        isDisabled
          ? 'border-gray-100 opacity-60'
          : isActive
          ? 'border-blue-300 ring-2 ring-blue-100'
          : isComplete
          ? 'border-green-200'
          : 'border-gray-200'
      }`}
    >
      <div className="flex items-start gap-4 mb-4">
        <div
          className={`flex-shrink-0 w-8 h-8 rounded-full flex items-center justify-center text-sm font-bold ${
            isComplete
              ? 'bg-green-100 text-green-600'
              : isActive
              ? 'bg-blue-500 text-white'
              : isDisabled
              ? 'bg-gray-100 text-gray-400'
              : 'bg-gray-100 text-gray-500'
          }`}
        >
          {isComplete ? <CheckCircle2 className="h-5 w-5" /> : step}
        </div>
        <div className="flex-1">
          <div className="flex items-center gap-2">
            <h3 className="font-semibold text-gray-900">{title}</h3>
            {isDisabled && (
              <span className="text-xs px-2 py-0.5 bg-gray-100 text-gray-500 rounded flex items-center gap-1">
                <Lock className="h-3 w-3" />
                Complete previous step
              </span>
            )}
            {isActive && (
              <span className="text-xs px-2 py-0.5 bg-blue-100 text-blue-700 rounded">
                Current Step
              </span>
            )}
          </div>
          <p className="text-sm text-gray-500 mt-0.5">{description}</p>
        </div>
      </div>
      {children}
    </div>
  )
}

// Action Card Component
interface ActionCardProps {
  icon: React.ElementType
  label: string
  description: string
  onClick: () => void
  isComplete?: boolean
  isActive?: boolean
  isDisabled?: boolean
  color?: 'blue' | 'purple' | 'green'
  badge?: string
  fullWidth?: boolean
}

function ActionCard({
  icon: Icon,
  label,
  description,
  onClick,
  isComplete,
  isActive,
  isDisabled,
  color = 'blue',
  badge,
  fullWidth,
}: ActionCardProps) {
  const colorClasses = {
    blue: {
      icon: 'text-blue-600',
      hover: 'hover:border-blue-300 hover:bg-blue-50',
      active: 'border-blue-400 bg-blue-50',
    },
    purple: {
      icon: 'text-purple-600',
      hover: 'hover:border-purple-300 hover:bg-purple-50',
      active: 'border-purple-400 bg-purple-50',
    },
    green: {
      icon: 'text-green-600',
      hover: 'hover:border-green-300 hover:bg-green-50',
      active: 'border-green-400 bg-green-50',
    },
  }

  const colors = colorClasses[color]

  if (isDisabled) {
    return (
      <div
        className={`flex items-center gap-3 p-3 rounded-lg border border-gray-100 bg-gray-50 cursor-not-allowed ${
          fullWidth ? 'col-span-full' : ''
        }`}
      >
        <div className="p-2 bg-gray-100 rounded-lg">
          <Icon className="h-5 w-5 text-gray-400" />
        </div>
        <div className="flex-1 min-w-0">
          <div className="flex items-center gap-2">
            <span className="text-sm font-medium text-gray-400">{label}</span>
            {badge && (
              <span className="text-xs px-1.5 py-0.5 bg-gray-200 text-gray-500 rounded">
                {badge}
              </span>
            )}
          </div>
          <p className="text-xs text-gray-400 truncate">{description}</p>
        </div>
        <Lock className="h-4 w-4 text-gray-300" />
      </div>
    )
  }

  return (
    <button
      onClick={onClick}
      className={`flex items-center gap-3 p-3 rounded-lg border transition-all text-left ${
        fullWidth ? 'col-span-full' : ''
      } ${
        isActive
          ? colors.active
          : isComplete
          ? 'border-green-200 bg-green-50/50'
          : `border-gray-200 ${colors.hover}`
      }`}
    >
      <div
        className={`p-2 rounded-lg ${
          isComplete ? 'bg-green-100' : isActive ? `bg-${color}-100` : 'bg-gray-100'
        }`}
      >
        <Icon
          className={`h-5 w-5 ${
            isComplete ? 'text-green-600' : isActive ? colors.icon : colors.icon
          }`}
        />
      </div>
      <div className="flex-1 min-w-0">
        <div className="flex items-center gap-2">
          <span className="text-sm font-medium text-gray-900">{label}</span>
          {badge && (
            <span
              className={`text-xs px-1.5 py-0.5 rounded ${
                color === 'purple'
                  ? 'bg-purple-100 text-purple-700'
                  : 'bg-blue-100 text-blue-700'
              }`}
            >
              {badge}
            </span>
          )}
        </div>
        <p className="text-xs text-gray-500 truncate">{description}</p>
      </div>
      {isComplete && <CheckCircle2 className="h-5 w-5 text-green-500 flex-shrink-0" />}
    </button>
  )
}
