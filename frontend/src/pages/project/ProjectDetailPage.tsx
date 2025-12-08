import { useParams, useNavigate, Link } from 'react-router-dom'
import { Layout } from '@/components/layout'
import { useProject, useDeleteProject } from '@/hooks/useProjects'
import { Button, Skeleton } from '@/components/ui'
import { StageIndicatorCompact } from '@/components/indexing'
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

  const statusActions = {
    created: { action: 'Upload Source', icon: Upload, to: `/projects/${id}/upload` },
    configuring: { action: 'Continue Setup', icon: Settings, to: `/projects/${id}/config` },
    uploaded: { action: 'Start Indexing', icon: Play, to: `/projects/${id}/indexing` },
    indexing: { action: 'View Progress', icon: Play, to: `/projects/${id}/indexing` },
    ready: { action: 'View Graph', icon: Network, to: `/projects/${id}/graph` },
    failed: { action: 'Retry Indexing', icon: Play, to: `/projects/${id}/indexing` },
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
                  {latest_job && ['indexing', 'ready', 'failed'].includes(project.status) && (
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

        {/* Quick Actions */}
        <div className="bg-white rounded-lg border border-gray-200 p-6">
          <h2 className="text-lg font-medium text-gray-900 mb-4">Quick Actions</h2>
          <div className="grid grid-cols-2 md:grid-cols-4 gap-4">
            <Link
              to={`/projects/${id}/upload`}
              className="flex flex-col items-center p-4 rounded-lg border border-gray-200 hover:border-blue-300 hover:bg-blue-50 transition-colors"
            >
              <Upload className="h-6 w-6 text-gray-600 mb-2" />
              <span className="text-sm font-medium text-gray-700">Upload Source</span>
            </Link>
            <Link
              to={`/projects/${id}/indexing`}
              className="flex flex-col items-center p-4 rounded-lg border border-gray-200 hover:border-blue-300 hover:bg-blue-50 transition-colors"
            >
              <Play className="h-6 w-6 text-gray-600 mb-2" />
              <span className="text-sm font-medium text-gray-700">Indexing</span>
            </Link>
            <Link
              to={`/projects/${id}/graph`}
              className="flex flex-col items-center p-4 rounded-lg border border-gray-200 hover:border-blue-300 hover:bg-blue-50 transition-colors"
            >
              <Network className="h-6 w-6 text-gray-600 mb-2" />
              <span className="text-sm font-medium text-gray-700">Graph</span>
            </Link>
            <Link
              to={`/projects/${id}/features`}
              className="flex flex-col items-center p-4 rounded-lg border border-gray-200 hover:border-blue-300 hover:bg-blue-50 transition-colors"
            >
              <Layers className="h-6 w-6 text-gray-600 mb-2" />
              <span className="text-sm font-medium text-gray-700">Features</span>
            </Link>
            <Link
              to={`/projects/${id}/system-prompt`}
              className="flex flex-col items-center p-4 rounded-lg border border-gray-200 hover:border-blue-300 hover:bg-blue-50 transition-colors"
            >
              <FileText className="h-6 w-6 text-gray-600 mb-2" />
              <span className="text-sm font-medium text-gray-700">System Prompt</span>
            </Link>
            <Link
              to={`/projects/${id}/enrichment-templates`}
              className="flex flex-col items-center p-4 rounded-lg border border-gray-200 hover:border-blue-300 hover:bg-blue-50 transition-colors"
            >
              <FileEdit className="h-6 w-6 text-gray-600 mb-2" />
              <span className="text-sm font-medium text-gray-700">Templates</span>
            </Link>
            <Link
              to={`/projects/${id}/config`}
              className="flex flex-col items-center p-4 rounded-lg border border-gray-200 hover:border-blue-300 hover:bg-blue-50 transition-colors"
            >
              <Settings className="h-6 w-6 text-gray-600 mb-2" />
              <span className="text-sm font-medium text-gray-700">Configuration</span>
            </Link>
          </div>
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
      </div>
    </Layout>
  )
}
