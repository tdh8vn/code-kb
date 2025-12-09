import { useParams, useNavigate, Link } from 'react-router-dom'
import { Layout } from '@/components/layout'
import { useProject, useDeleteProject } from '@/hooks/useProjects'
import { Button, Skeleton } from '@/components/ui'
import { StageIndicatorCompact } from '@/components/indexing'
import { FeatureMappingDialog } from '@/components/features'
import {
  ArrowLeft,
  Upload,
  Play,
  Settings,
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

  // Status mapping for next action
  // ProjectStatus: 'created' | 'uploading' | 'uploaded' | 'indexing' | 'indexed' | 'configured' | 'enriching' | 'enriched' | 'error' | 'deleted'
  const statusActions = {
    created: { action: 'Upload Source', icon: Upload, to: `/projects/${id}/upload` },
    uploading: { action: 'View Progress', icon: Upload, to: `/projects/${id}/upload` },
    uploaded: { action: 'View Index Plan', icon: FileSearch, to: `/projects/${id}/index-plan` },
    indexing: { action: 'View Progress', icon: Play, to: `/projects/${id}/indexing` },
    indexed: { action: 'Configure', icon: Settings, to: `/projects/${id}/post-index-config` },
    configured: { action: 'Start Enrichment', icon: Sparkles, to: `/projects/${id}/indexing` },
    enriching: { action: 'View Progress', icon: Sparkles, to: `/projects/${id}/indexing` },
    enriched: { action: 'View Graph', icon: Network, to: `/projects/${id}/graph` },
    error: { action: 'Retry', icon: Play, to: `/projects/${id}/indexing` },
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

        {/* Workflow Steps - 5 Step Workflow */}
        {/* ProjectStatus: 'created' | 'uploading' | 'uploaded' | 'indexing' | 'indexed' | 'configured' | 'enriching' | 'enriched' | 'error' */}
        <div className="space-y-4">
          {/* Step 1: Setup */}
          <WorkflowSection
            step={1}
            title="Setup"
            description="Upload source code and configure project settings"
            isComplete={!['created', 'uploading'].includes(project.status)}
            isActive={['created', 'uploading'].includes(project.status)}
          >
            <div className="grid grid-cols-2 gap-3">
              <ActionCard
                icon={Upload}
                label="Upload Source"
                description="Upload ZIP or connect Git"
                onClick={() => navigate(`/projects/${id}/upload`)}
                isComplete={!['created', 'uploading'].includes(project.status)}
                isActive={project.status === 'uploading'}
              />
              <ActionCard
                icon={Settings}
                label="Project Settings"
                description="Basic configuration"
                onClick={() => navigate(`/projects/${id}/config`)}
              />
            </div>
          </WorkflowSection>

          {/* Step 2: Index Plan & Parsing */}
          <WorkflowSection
            step={2}
            title="Index Plan & Parsing"
            description="Preview index plan and parse your codebase"
            isComplete={['indexed', 'configured', 'enriching', 'enriched'].includes(project.status)}
            isActive={['uploaded', 'indexing'].includes(project.status)}
            isDisabled={['created', 'uploading'].includes(project.status)}
          >
            <div className="grid grid-cols-2 gap-3">
              <ActionCard
                icon={FileSearch}
                label="View Index Plan"
                description="Preview files to be indexed"
                onClick={() => navigate(`/projects/${id}/index-plan`)}
                isDisabled={['created', 'uploading'].includes(project.status)}
                isComplete={['indexed', 'configured', 'enriching', 'enriched'].includes(project.status)}
                color="blue"
              />
              <ActionCard
                icon={project.status === 'indexing' ? Sparkles : Play}
                label={project.status === 'indexing' ? 'View Progress' : 'Start Parsing'}
                description={
                  project.status === 'indexing'
                    ? 'Parsing in progress...'
                    : ['indexed', 'configured', 'enriching', 'enriched'].includes(project.status)
                    ? 'Parsing complete'
                    : 'Parse and extract entities'
                }
                onClick={() => navigate(`/projects/${id}/indexing`)}
                isDisabled={['created', 'uploading'].includes(project.status)}
                isComplete={['indexed', 'configured', 'enriching', 'enriched'].includes(project.status)}
                isActive={project.status === 'indexing'}
              />
            </div>
          </WorkflowSection>

          {/* Step 3: Post-Index Configuration */}
          <WorkflowSection
            step={3}
            title="Post-Index Configuration"
            description="Configure features, agent.md, enrichment rules, and dynamic nodes"
            isComplete={['configured', 'enriching', 'enriched'].includes(project.status)}
            isActive={project.status === 'indexed'}
            isDisabled={!['indexed', 'configured', 'enriching', 'enriched'].includes(project.status)}
          >
            <div className="grid grid-cols-4 gap-3">
              <ActionCard
                icon={Layers}
                label="Features"
                description="Business domains"
                onClick={() => navigate(`/projects/${id}/post-index-config`)}
                color="purple"
                isDisabled={!['indexed', 'configured', 'enriching', 'enriched'].includes(project.status)}
                isComplete={['configured', 'enriching', 'enriched'].includes(project.status)}
              />
              <ActionCard
                icon={FileText}
                label="Agent.md"
                description="AI context"
                onClick={() => navigate(`/projects/${id}/post-index-config`)}
                isDisabled={!['indexed', 'configured', 'enriching', 'enriched'].includes(project.status)}
                isComplete={['configured', 'enriching', 'enriched'].includes(project.status)}
              />
              <ActionCard
                icon={FileEdit}
                label="Rules"
                description="Enrichment rules"
                onClick={() => navigate(`/projects/${id}/post-index-config`)}
                isDisabled={!['indexed', 'configured', 'enriching', 'enriched'].includes(project.status)}
                isComplete={['configured', 'enriching', 'enriched'].includes(project.status)}
              />
              <ActionCard
                icon={Layers}
                label="Dynamic Nodes"
                description="Non-indexed files"
                onClick={() => navigate(`/projects/${id}/post-index-config`)}
                isDisabled={!['indexed', 'configured', 'enriching', 'enriched'].includes(project.status)}
                isComplete={['configured', 'enriching', 'enriched'].includes(project.status)}
              />
            </div>
          </WorkflowSection>

          {/* Step 4: Enrichment */}
          <WorkflowSection
            step={4}
            title="Enrichment"
            description="Enrich code entities with LLM-generated metadata"
            isComplete={project.status === 'enriched'}
            isActive={['configured', 'enriching'].includes(project.status)}
            isDisabled={!['configured', 'enriching', 'enriched'].includes(project.status)}
          >
            <div className="grid grid-cols-2 gap-3">
              <ActionCard
                icon={FileEdit}
                label="Templates"
                description="Enrichment templates"
                onClick={() => navigate(`/projects/${id}/enrichment-templates`)}
                isDisabled={!['configured', 'enriching', 'enriched'].includes(project.status)}
              />
              <ActionCard
                icon={project.status === 'enriching' ? Sparkles : Play}
                label={project.status === 'enriching' ? 'View Progress' : project.status === 'enriched' ? 'Re-enrich' : 'Start Enrichment'}
                description={
                  project.status === 'enriching'
                    ? 'Enrichment in progress...'
                    : project.status === 'enriched'
                    ? 'Enrichment complete'
                    : 'Enrich with LLM'
                }
                onClick={() => navigate(`/projects/${id}/indexing`)}
                isDisabled={!['configured', 'enriching', 'enriched'].includes(project.status)}
                isActive={project.status === 'enriching'}
                isComplete={project.status === 'enriched'}
                color="purple"
              />
            </div>
          </WorkflowSection>

          {/* Step 5: Explore */}
          <WorkflowSection
            step={5}
            title="Explore"
            description="Browse and query your enriched code knowledge graph"
            isComplete={false}
            isActive={project.status === 'enriched'}
            isDisabled={!['indexed', 'configured', 'enriching', 'enriched'].includes(project.status)}
          >
            <div className="grid grid-cols-1 gap-3">
              <ActionCard
                icon={Network}
                label="View Graph"
                description="Explore code relationships and entities"
                onClick={() => navigate(`/projects/${id}/graph`)}
                isDisabled={!['indexed', 'configured', 'enriching', 'enriched'].includes(project.status)}
                color="green"
                fullWidth
              />
            </div>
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
